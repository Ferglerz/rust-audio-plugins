use super::*;
use nih_plug::prelude::FloatParam;
use nih_plug_vizia::widgets::util::ModifiersExt;
use pleasant_ui::param;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum GalaxyDragSource {
    Atlas,
    BankSelector,
    GalaxyButton,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DragAxis {
    Horizontal,
    Vertical,
}

/// Diagonal-safe drag axis lock: supports both horizontal and vertical drags
/// (with up equivalent to right), prevents diagonal double-speed, ignores small
/// incidental orthogonal wobble (including near clamped ends), and unlocks/relocks
/// when the user deliberately switches direction (e.g. left then up).
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct AxisLock {
    last: (f32, f32),
    axis: Option<DragAxis>,
    acc_x: f32,
    acc_y: f32,
    ortho: f32,
    along: f32,
}

impl AxisLock {
    pub(super) fn reset(&mut self, pos: (f32, f32)) {
        *self = Self {
            last: pos,
            axis: None,
            acc_x: 0.,
            acc_y: 0.,
            ortho: 0.,
            along: 0.,
        };
    }

    pub(super) fn step(&mut self, x: f32, y: f32) -> f32 {
        let dx = x - self.last.0;
        let dy = self.last.1 - y; // up == right
        self.last = (x, y);
        if dx == 0. && dy == 0. {
            return 0.;
        }
        match self.axis {
            None => {
                // Pure single-axis input responds immediately without lag.
                if dy == 0. {
                    self.acc_x += dx;
                    if self.acc_x.abs() >= 4. {
                        self.axis = Some(DragAxis::Horizontal);
                    }
                    return dx;
                }
                if dx == 0. {
                    self.acc_y += dy;
                    if self.acc_y.abs() >= 4. {
                        self.axis = Some(DragAxis::Vertical);
                    }
                    return dy;
                }
                self.acc_x += dx;
                self.acc_y += dy;
                let ax = self.acc_x.abs();
                let ay = self.acc_y.abs();
                if ax >= 5. && ax >= ay * 1.25 {
                    self.axis = Some(DragAxis::Horizontal);
                    let out = self.acc_x;
                    self.acc_x = 0.;
                    self.acc_y = 0.;
                    out
                } else if ay >= 5. && ay >= ax * 1.25 {
                    self.axis = Some(DragAxis::Vertical);
                    let out = self.acc_y;
                    self.acc_x = 0.;
                    self.acc_y = 0.;
                    out
                } else if ax.max(ay) >= 9. {
                    if ax >= ay {
                        self.axis = Some(DragAxis::Horizontal);
                        let out = self.acc_x;
                        self.acc_x = 0.;
                        self.acc_y = 0.;
                        out
                    } else {
                        self.axis = Some(DragAxis::Vertical);
                        let out = self.acc_y;
                        self.acc_x = 0.;
                        self.acc_y = 0.;
                        out
                    }
                } else {
                    0.
                }
            }
            Some(DragAxis::Horizontal) => {
                if self.ortho == 0. || dy.signum() == self.ortho.signum() {
                    self.ortho += dy;
                } else {
                    self.ortho = dy;
                }
                self.along = self.along * 0.82 + dx.abs();
                if self.ortho.abs() >= 14. && self.ortho.abs() >= self.along * 1.45 {
                    self.axis = Some(DragAxis::Vertical);
                    let out = self.ortho;
                    self.ortho = 0.;
                    self.along = 0.;
                    return out;
                }
                dx
            }
            Some(DragAxis::Vertical) => {
                if self.ortho == 0. || dx.signum() == self.ortho.signum() {
                    self.ortho += dx;
                } else {
                    self.ortho = dx;
                }
                self.along = self.along * 0.82 + dy.abs();
                if self.ortho.abs() >= 14. && self.ortho.abs() >= self.along * 1.45 {
                    self.axis = Some(DragAxis::Horizontal);
                    let out = self.ortho;
                    self.ortho = 0.;
                    self.along = 0.;
                    return out;
                }
                dy
            }
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum Drag {
    Planet { slot: usize, start: (f32,f32) },
    Wheel(usize),
    Adjust {
        key: Value,
        last: (f32, f32),
        n: f32,
        started: bool,
    },
    Voices(VoiceDial),
    Field(Value, fields::Field),
    EnvPoint {
        start: usize,
        node: usize,
        at: (f32, f32),
        initial: [f32; 4],
        changed: [bool; 4],
    },
    Filter(usize),
    Eq(eq::DragPoint),
    Pad(pads::Pad),
    Speed(usize, f32),
    GestureBar(usize, usize),
    Insert {
        slot: usize,
        grab: f32,
        start_y: f32,
        moved: bool,
    },
    ScListen,
    RouteArm { source: usize, start: (f32, f32) },
    Route(usize),
    Offset {
        target: crate::unison::SpreadRow,
        voice: usize,
        changed: bool,
    },
    Graph(usize),
    Frames(usize),
    Position(Value, f32, f32, f32),
    Draw(usize, (usize, f32)),
    Node(usize, usize),
    Bend(usize, usize, f32, f32),
    GalaxyCamera { last: (f32, f32) },
    GalaxyToKey {
        bank_index: usize,
        start: (f32, f32),
        dragged: bool,
        source: GalaxyDragSource,
    },
}

// Single 1–16 voice parameter with integer stepping and Eco clamp at 4.
#[derive(Clone, Copy)]
pub(super) struct VoiceDial {
    osc: usize,
    y: f32,
    position: f32,
    initial: f32,
    value: f32,
    started: bool,
    eco: bool,
}

impl VoiceDial {
    fn new(ui: &Surface, osc: usize, y: f32) -> Self {
        let k = ui.sound().knobs;
        let initial = k[stack(osc)];
        let eco = ui.controls.design.read().eco;
        let count = voice_count(osc, &k).min(if eco { 4 } else { 16 });
        Self {
            osc,
            y,
            position: count as f32,
            initial,
            value: initial,
            started: false,
            eco,
        }
    }
    fn key(self) -> Value {
        Value::Knob(stack(self.osc))
    }
    fn step(&mut self, ui: &Surface, cx: &mut EventContext, delta: f32) {
        let max = if self.eco { 4. } else { 16. };
        self.position = (self.position + delta).clamp(1., max);
        let count = self.position.round() as usize;
        let next = voice_value(count);
        if (next - self.value).abs() < 1e-5 {
            return;
        }
        let target = if count == (1 + (self.initial * 15.).round() as usize) {
            self.initial
        } else {
            next
        };
        self.write(ui, cx, target);
    }
    fn write(&mut self, ui: &Surface, cx: &mut EventContext, value: f32) {
        if (self.value - value).abs() < 1e-5 {
            return;
        }
        if !self.started {
            self.key().start(ui, cx);
            self.started = true;
        }
        self.key().set(ui, cx, value);
        self.value = value;
    }
    fn finish(self, ui: &Surface, cx: &mut EventContext) {
        if self.started {
            self.key().end(ui, cx);
        }
    }
}

fn voice_osc(key: Value) -> Option<usize> {
    (0..3).find(|&j| key == Value::Knob(stack(j)))
}

impl Value {
    fn reset(self, ui: &Surface, cx: &mut EventContext) {
        let n = match self {
            Self::Depth(..) | Self::SceneDepth(..) => 0.5,
            _ => self.param(&ui.controls).default_normalized_value(),
        };
        self.once(ui, cx, n);
    }

    fn param(self, c: &Controls) -> &FloatParam {
        match self {
            Self::Knob(i) => &c.live[CHANNEL[i]].knob,
            Self::Depth(s, i) => &c.live[CHANNEL[i]].routes[s].amount,
            Self::Morph(i) => &c.morph[i].amount,
            Self::SceneDepth(s, i) => &c.connections[connection(s, i)].depth,
            Self::Fade => &c.fade,
            Self::Macro(j) => &c.macros[j].amount,
        }
    }
    pub(super) fn value(self, ui: &Surface) -> f32 {
        match self {
            Self::Knob(i) => {
                let k = ui.sound().knobs;
                k[env_edit_key(&k, i)]
            }
            Self::Depth(s, i) => 0.5 + 0.5 * ui.sound().depth[s][i],
            Self::Morph(i) => ui.orbit_amounts()[i],
            _ => self.param(&ui.controls).unmodulated_normalized_value(),
        }
    }
    fn edit_group(self, ui: &Surface, mut visit: impl FnMut(Self)) {
        if let Self::Knob(key) = self {
            if env_index(key).is_some() || (LINK_ADSR..N).contains(&key) {
                let k = ui.sound().knobs;
                let target = env_edit_key(&k, key);
                if (LINK_ADSR..N).contains(&target) && editing_linked(&k) {
                    // Seed the independent version while the two designs still
                    // match. Once any stage differs, keep both endpoints intact.
                    if ADSR.iter().all(|&a| k[a..a + 4] == k[LINK_ADSR..LINK_ADSR + 4]) {
                        for a in ADSR {
                            visit(Self::Knob(a + (target - LINK_ADSR)));
                        }
                    }
                    visit(Self::Knob(target));
                    return;
                }
            }
        }
        visit(self);
    }
    pub(super) fn start(self, ui: &Surface, cx: &mut EventContext) {
        self.edit_group(ui, |v| v.start_one(ui, cx));
    }
    fn start_one(self, ui: &Surface, cx: &mut EventContext) {
        if let Self::Knob(key) | Self::Depth(_, key) = self {
            if ui.controls.solo().is_some() {
                return;
            }
            // A multi-axis edit shares one cue-to-Live copy. Host changes
            // are queued until this event returns, so a second copy would
            // overwrite the first axis or the automatic Blend enable.
            if !ui.dirty.get() && !ORBIT_CONTROLS.contains(&key) {
                ui.edit_live(cx);
            }
        }
        param::begin(cx, self.param(&ui.controls).as_ptr());
    }
    pub(super) fn set(self, ui: &Surface, cx: &mut EventContext, n: f32) {
        self.edit_group(ui, |v| v.set_one(ui, cx, n));
    }
    fn set_one(self, ui: &Surface, cx: &mut EventContext, n: f32) {
        if let Some(slot) = ui
            .controls
            .solo()
            .filter(|_| matches!(self, Self::Knob(_) | Self::Depth(..)))
        {
            let mut bank = ui.controls.bank.write();
            let Some(scene) = bank.slots[slot].as_mut() else {
                return;
            };
            let dest = match self {
                Self::Knob(k) => &mut scene.sound.knobs[k],
                Self::Depth(s, k) => &mut scene.sound.depth[s][k],
                _ => unreachable!(),
            };
            *dest = self.param(&ui.controls).preview_plain(n);
            ui.dirty.set(true);
            return;
        }
        ui.dirty.set(true);
        param::set_normalized(cx, self.param(&ui.controls).as_ptr(), n);
    }
    pub(super) fn end(self, ui: &Surface, cx: &mut EventContext) {
        if ui.controls.solo().is_some() && matches!(self, Self::Knob(_) | Self::Depth(..)) {
            ui.bank_edited(cx);
            return;
        }
        self.edit_group(ui, |v| param::end(cx, v.param(&ui.controls).as_ptr()));
    }
    pub(super) fn once(self, ui: &Surface, cx: &mut EventContext, n: f32) {
        self.start(ui, cx);
        self.set(ui, cx, n);
        self.end(ui, cx);
    }
}

pub(super) fn destination(over: Option<Hit>) -> Option<usize> {
    match over {
        Some(Hit::Wave(i) | Hit::Value(Value::Knob(i) | Value::Depth(_, i))) => Some(i),
        Some(Hit::Filter(j)) => Some(FILTER_KEYS[j]),
        Some(Hit::EqPoint(_, i)) => Some(i),
        _ => None,
    }
}

impl Surface {
    pub(super) fn select_source(&mut self, source: usize) {
        self.last_source = source;
        self.selected = Some(source);
        self.matrix.set_source(source);
    }

    pub(super) fn toggle_depth(&mut self, over: Option<Hit>) {
        if self.selected.take().is_some() {
            return;
        }
        let source = match over {
            Some(Hit::Source(s) | Hit::MotionExpand(s)) => s,
            Some(Hit::EditGroup(g)) => self.last_group_source[g as usize],
            Some(Hit::Curve(j) | Hit::Lfo(j, _) | Hit::Speed(j)) => {
                if j < 2 {
                    j
                } else {
                    j + 13
                }
            }
            Some(Hit::Value(Value::Macro(i))) => 9 + i,
            Some(Hit::Value(Value::Depth(s, _) | Value::SceneDepth(s, _))) => s,
            _ => self.last_source,
        };
        self.select_source(source);
    }

    pub(super) fn bank_edited(&self, cx: &mut EventContext) {
        self.dirty.set(true);
        let edited = &self.controls.edited;
        param::set_normalized_once(cx, edited.as_ptr(), if edited.value() { 0. } else { 1. });
    }

    fn orbit_amounts(&self) -> crate::morph::Weights {
        let f = self.monitor.frame.read();
        self.controls.scene_weights(
            &self.controls.bank.read(),
            &self.controls.working(),
            f.orbit,
            f.note as u8,
        )
    }

    fn set_morphs(
        &self,
        cx: &mut EventContext,
        amounts: crate::morph::Weights,
        skip: Option<usize>,
    ) {
        for (i, (m, amount)) in self.controls.morph.iter().zip(amounts).enumerate() {
            if skip != Some(i) && m.amount.unmodulated_normalized_value() != amount {
                self.dirty.set(true);
                param::set_normalized_once(cx, m.amount.as_ptr(), amount);
            }
        }
    }

    fn centre_orbit(&self, cx: &mut EventContext) {
        for (i, n) in [(196, 0.5), (197, 0.5), (199, 0.), (209, 0.)] {
            let p = Value::Knob(i).param(&self.controls);
            if p.unmodulated_normalized_value() != n {
                self.dirty.set(true);
                param::set_normalized_once(cx, p.as_ptr(), n);
            }
        }
    }

    fn recall(&self, cx: &mut EventContext, cue: usize) {
        let c = &self.controls;
        self.set_morphs(cx, Default::default(), None);
        self.centre_orbit(cx);
        if cue != self.cue() {
            self.dirty.set(true);
            param::set_normalized_once(cx, c.cue.as_ptr(), c.cue.preview_normalized(cue as i32));
        }
    }

    /// Editing a recalled patch forks it to Live. Only changed host parameters
    /// get gestures. The stored scene stays intact until Save.
    fn write_live(&self, cx: &mut EventContext, sound: &Patch) {
        self.write_patch(cx, sound);
        self.recall(cx, LIVE);
    }
    pub(super) fn write_patch(&self, cx: &mut EventContext, sound: &Patch) {
        let write = |cx: &mut EventContext, p: &FloatParam, value: f32| {
            if (p.unmodulated_plain_value() - value).abs() > 1e-6 {
                self.dirty.set(true);
                param::set_normalized_once(cx, p.as_ptr(), p.preview_normalized(value));
            }
        };
        for (i, dest) in DESTINATIONS.into_iter().zip(self.controls.live.iter()) {
            write(cx, &dest.knob, sound.knobs[i]);
            for (s, route) in dest.routes.iter().enumerate() {
                write(cx, &route.amount, sound.depth[s][i]);
            }
        }
    }

    fn timbre_cue(&self) -> usize {
        self.controls.solo().map_or_else(
            || crate::morph::dominant_cue(self.cue(), self.orbit_amounts()),
            |i| FIRST + i,
        )
    }

    fn store_timbre(&self, i: usize) {
        let source = self.timbre_cue().checked_sub(FIRST);
        let d = self.controls.design.read();
        let mut lib = self.controls.library.write();
        if let Some(t) = source.and_then(|j| lib.snapshots[j].clone()) {
            lib.snapshots[i] = Some(t);
        } else {
            lib.store(i, &d);
        }
    }
    fn copy_timbre(&self, cue: usize) {
        let mut d = self.controls.design.write();
        let mut lib = self.controls.library.write();
        if let Some(t) = lib.snapshot(cue) {
            t.apply(&mut d);
            let clips = t.clips.clone();
            lib.tables = t.tables.clone();
            lib.clips = clips;
        }
    }
    pub(super) fn edit_live(&self, cx: &mut EventContext) {
        if self.cue() != LIVE || self.orbit_amounts().iter().any(|&w| w > 0.) {
            self.copy_timbre(self.timbre_cue());
            self.write_live(cx, &self.sound());
        }
    }

    fn preview_target(&self, s: usize, h: Option<Hit>) -> Option<Preview> {
        if h.is_some_and(|hit| self.state(hit).blocked()) {
            return None;
        }
        let target = match h {
            Some(Hit::Value(Value::SceneDepth(source, _) | Value::Depth(source, _)))
                if s != source =>
            {
                None
            }
            Some(Hit::Value(Value::Morph(i) | Value::SceneDepth(_, i)))
                if self.controls.bank.read().slots[i].is_some() =>
            {
                Some(Preview::Scene(s, i, None))
            }
            Some(Hit::Cue(c))
                if c >= FIRST && self.compact_orbit() && self.controls.bank.read().slots[c - FIRST].is_some() =>
            {
                Some(Preview::Scene(s, c - FIRST, None))
            }
            _ => destination(h).map(|i| Preview::Sound(s, i, None)),
        }?;
        let target = match target {
            Preview::Scene(s, i, None)
                if self.controls.connections[connection(s, i)].depth.value() == 0. =>
            {
                let amount = self.orbit_amounts()[i];
                Preview::Scene(s, i, (amount > 0.).then(|| scene_drop(amount)))
            }
            _ => target,
        };
        // Preserve wheel changes across mouse moves on the same destination only.
        match (target, self.preview()) {
            (Preview::Sound(s, i, _), Some(old @ Preview::Sound(a, b, _)))
            | (Preview::Scene(s, i, _), Some(old @ Preview::Scene(a, b, _)))
                if (s, i) == (a, b) =>
            {
                Some(old)
            }
            _ => Some(target),
        }
    }

    fn adjust_preview(&self, preview: Preview, delta: f32) -> Preview {
        let adjust = |n: f32| Some((n + delta).clamp(-1., 1.));
        match preview {
            Preview::Sound(s, i, depth) => Preview::Sound(
                s,
                i,
                adjust(depth.unwrap_or_else(|| self.sound().preview_depth(s, i))),
            ),
            Preview::Scene(s, i, _) => Preview::Scene(
                s,
                i,
                adjust(self.controls.scene_route(s, i, Some(preview)).depth),
            ),
        }
    }

    fn toggle_option(&self, cx: &mut EventContext, opt: OptionKey) {
        let Value::SceneDepth(s, i) = self.matrix.selected() else {
            return;
        };
        if self.controls.bank.read().slots[i].is_none() {
            return;
        }
        let r = &self.controls.connections[connection(s, i)];
        let toggle = match opt {
            OptionKey::Scope => &r.per_note,
            OptionKey::Polarity => &r.bipolar,
            OptionKey::Bypass => &r.bypass,
            OptionKey::Remove => {
                self.remove_route(cx, s, i);
                return;
            }
        };
        self.dirty.set(true);
        param::set_normalized_once(
            cx,
            toggle.as_ptr(),
            1. - toggle.unmodulated_normalized_value(),
        );
    }

    pub(super) fn remove_route(&self, cx: &mut EventContext, s: usize, i: usize) {
        let mut design = self.controls.design.write();
        let key = crate::timing::id(s, N + i);
        let changed = design.scene[s][i] != 0
            || design.scene_via[s][i] != 0
            || design.timing.get(key).is_some();
        design.timing.set(crate::timing::Setting {
            key,
            ..Default::default()
        });
        design.scene_via[s][i] = 0;
        design.scene[s][i] = 0;
        drop(design);
        if changed {
            self.bank_edited(cx);
        }
        let r = &self.controls.connections[connection(s, i)];
        if r.depth.unmodulated_plain_value() != 0. {
            Value::SceneDepth(s, i).once(self, cx, 0.5);
        }
        for toggle in [&r.per_note, &r.bipolar, &r.bypass] {
            let default = toggle.default_normalized_value();
            if toggle.unmodulated_normalized_value() != default {
                self.dirty.set(true);
                param::set_normalized_once(cx, toggle.as_ptr(), default);
            }
        }
    }

    fn curve_down(&mut self, cx: &mut EventContext, j: usize, x: f32, y: f32, remove: bool) {
        let (l, t, w, h) = curve(j);
        let mut lfo = self.controls.edit_curve(j);
        if remove && !lfo.custom {
            return;
        }
        let px = ((x - l) / w).clamp(0., 1.);
        let py = (1. - 2. * (y - t) / h).clamp(-1., 1.);
        let near = |a: f32, b: f32| ((a - px) * w).hypot((b - py) * h * 0.5) < 8.;
        let node = lfo.nodes().iter().position(|p| near(p.x, p.y));
        let bend = lfo.nodes().windows(2).position(|p| {
            let mx = (p[0].x + p[1].x) * 0.5;
            near(mx, lfo.sample(mx, 0.))
        });
        if remove {
            if let Some(i) = node {
                if j >= 4 && lfo.count <= 4 {
                    return;
                }
                lfo.remove(i);
            } else if let Some(i) = bend {
                lfo.points[i].bend = 0.;
            } else {
                return;
            }
        } else if let Some(i) = node {
            lfo.custom = true;
            self.drag = Some(Drag::Node(j, i));
        } else if let Some(i) = bend.filter(|_| lfo.custom) {
            self.drag = Some(Drag::Bend(j, i, y, lfo.points[i].bend));
            return;
        } else if let Some(i) = lfo.insert(px, py) {
            self.drag = Some(Drag::Node(j, i));
        } else {
            return;
        }
        drop(lfo);
        if remove {
            self.bank_edited(cx);
        }
    }

    fn lfo_option(&self, cx: &mut EventContext, j: usize, k: LfoButton) {
        if j >= 2 && k == LfoButton::Reset {
            let mut curves = self.controls.edit_curves();
            let defaults = crate::modulation::Curves::default();
            if j >= 4 {
                curves.hold[j - 4] = 0;
                curves.loop_from[j - 4] = 0;
            }
            curves.shapes[j - 2] = defaults.shapes[j - 2];
            curves.rates[j - 2] = defaults.rates[j - 2];
            drop(curves);
            self.bank_edited(cx);
            return;
        }
        let mut l = self.controls.edit_curve(j);
        match k {
            LfoButton::Division | LfoButton::Stereo | LfoButton::Mode => unreachable!(),
            LfoButton::Key => l.keytrack = !l.keytrack,
            LfoButton::Custom => l.custom = !l.custom,
            LfoButton::Reset => *l = Lfo::default(),
        }
        drop(l);
        self.bank_edited(cx);
    }

    pub(super) fn open_page(&mut self, page: Page) {
        self.navigate(page, false);
    }

    fn navigate(&mut self, page: Page, returning: bool) {
        self.orbit_menu = false;
        let from = self.page;
        let page = if page == Page::Library && from == Page::Library {
            self.previous
        } else {
            page
        };
        if page == Page::Orbit {
            if !returning && from != Page::Orbit {
                self.previous = from;
            }
            self.page = Page::Orbit;
            self.enter_orbit(None);
            return;
        }
        if self.orbit_expanded {
            self.leave_orbit();
        }
        self.assets.inspect = None;
        if from == page {
            return;
        }
        // Back retraces links through Inputs and Flow. Switching a
        // focused bus is still the same editor, so it needs no new entry.
        // A destination can be on the same page we came from. Only Back
        // consumes history, so following that link still offers a return.
        if !(returning || from.inputs() && page.inputs()) {
            if from.inputs() || page.inputs() || from == Page::Paths || page == Page::Paths {
                self.back.retain(|&previous| previous != from);
                self.back.push(from);
            } else {
                self.back.clear();
            }
        }
        self.highlight = None;
        self.expression = None;
        self.assets.error = None;
        self.rack_motion.set(None);
        if let Page::Motion(s) = page {
            if let Some(g) = ModGroup::for_source(s) {
                self.last_group_source[g as usize] = s;
            }
        }
        if from == Page::Library {
            self.browser.searching = false;
            self.browser.naming = None;
        }
        if page == Page::Library {
            if !returning {
                self.previous = from;
            }
            self.browser.refresh();
        }
        if let Some(j) = page.overview_osc() {
            self.last_osc = j;
            self.last_overview = page;
        }
        self.accordion = match (from.detail(), page.detail()) {
            (Some(old), Some(new)) if old != new => {
                Some((self.detail_shares(old), std::time::Instant::now()))
            }
            (Some(_), Some(_)) => self.accordion,
            _ => None,
        };
        self.page = page;
        let same_editor = from.overview_osc().is_some() && page.overview_osc().is_some()
            || matches!((from, page), (Page::Motion(_), Page::Motion(_)));
        self.slide = (!same_editor).then(|| (from, std::time::Instant::now()));
        self.animating.set(true);
    }

    fn action(&mut self, cx: &mut EventContext, h: Hit) {
        if matches!(h, Hit::Cue(_)) || (h == Hit::Cancel && self.armed.is_none()) {
            self.controls.set_solo(None);
            self.orbit_panels.biospheres = false;
        }
        if h != Hit::Clear {
            self.confirm_clear = false;
        }
        match h {
            Hit::Timing | Hit::Silence(_) | Hit::ActiveFilter | Hit::Delete(_) => {
                self.active_action(cx, h)
            }
            Hit::History(redo) => self.history_step(cx, redo),
            Hit::Voicing(_) | Hit::Scale(_) | Hit::KeepPatchTails => self.play_action(cx, h),
            Hit::LibraryOption(_)
            | Hit::Preset(_)
            | Hit::Fav(_)
            | Hit::Damaged(_)
            | Hit::PresetBank
            | Hit::NewBank
            | Hit::FilterTag(_)
            | Hit::FilterFav
            | Hit::FilterAll
            | Hit::FilterMode
            | Hit::EditPresetTags
            | Hit::LoadPart(_)
            | Hit::LoadAll
            | Hit::Search
            | Hit::ClearSearch
            | Hit::SaveDirect
            | Hit::Save
            | Hit::ImportPreset
            | Hit::Refresh => self.library_action(cx, h),
            Hit::Import => {
                if let Page::Oscillators(osc) = self.page {
                    self.assets.error = None;
                    match sources::choose_wav()
                        .and_then(|path| path.map(|p| self.load_wav(cx, osc, &p)).transpose())
                    {
                        Ok(Some(())) => {
                            if self.engines()[osc].file()
                                && self.sound().knobs[POSITIONS[osc] + 4] == 0.
                            {
                                Value::Knob(POSITIONS[osc] + 4).once(self, cx, 0.65);
                            }
                            self.bank_edited(cx);
                        }
                        Ok(None) => (),
                        Err(msg) => self.assets.error = Some(msg),
                    }
                }
            }
            Hit::Restore => {
                if let Page::Oscillators(osc) = self.page {
                    self.assets.error = None;
                    if self.controls.solo().is_none() {
                        self.edit_live(cx);
                    }
                    if self.engines()[osc].file() {
                        let old = self.controls.edit_clip(osc).take();
                        drop(old);
                    } else {
                        let old = self.controls.edit_table(osc).take();
                        drop(old);
                    }
                    self.bank_edited(cx);
                }
            }
            Hit::InspectorTiming => self.inspector.timing = !self.inspector.timing,
            Hit::InspectAxis(k) => {
                self.inspector.set(Value::Knob(k));
                self.inspector.pinned = true;
            }
            Hit::Rail(open) => self.inspector.show(open),
            Hit::Pin => self.inspector.pinned = !self.inspector.pinned,
            Hit::InspectScene(i) => self.inspector.inspect_scene(i),
            Hit::InspectBack => self.inspector.back(),
            Hit::EditGroup(group) => self.edit_group(group),
            Hit::MotionExpand(s) => self.edit_source(s),
            Hit::Reveal(k) => self.reveal(k),
            Hit::Oscillator(j) => self.focus_control(Page::Oscillators(j), osc_column(j)),
            Hit::Eco => {
                let mut design = self.controls.design.write();
                design.eco = !design.eco;
                drop(design);
                self.bank_edited(cx);
            }
            Hit::PreEqToggle(bus) => {
                let target = match bus {
                    EqBus::DelayPre => RackDetail::DelayPreEq,
                    _ => RackDetail::ReverbPreEq,
                };
                self.set_rack_detail((self.rack_detail != Some(target)).then_some(target));
            }
            Hit::VocToggle => {
                let open = self.rack_detail == Some(RackDetail::Vocoder);
                self.set_rack_detail((!open).then_some(RackDetail::Vocoder));
            }
            Hit::FilterLoopToggle => {
                let patch = self.sound();
                let open = !self.filter_loop_visible(&patch);
                self.filter_loop_open = (open != self.filter_loop_needed(&patch)).then_some(open);
            }
            Hit::FlowEqFocus(bus) => {
                let slot = usize::from(bus == EqBus::PostFx);
                self.focus_control(Page::Paths, FLOW_EQ_CARD[slot]);
            }
            Hit::RackSlot(slot)
                if self.page == Page::Effects
                    && self.rack_detail == Some(RackDetail::Shaper)
                    && self.controls.view_design().order.ids()[slot] == crate::effects::SHAPER =>
            {
                self.set_rack_view(None)
            }
            Hit::RackSlot(slot) => self.focus_rack_slot(slot),
            Hit::RackToggle(unit) => self.toggle_rack_unit(unit),
            Hit::Inputs if !self.page.inputs() && !self.back.last().is_some_and(|p| p.inputs()) => {
                self.open_page(Page::Motion(MAIN_MOD));
            }
            Hit::Inputs | Hit::Back => {
                let page = self.back.pop().unwrap_or_default();
                self.navigate(page, true);
            }
            Hit::InputDestinations(bus) => {
                self.input_pages[bus] = self.input_pages[bus].is_none().then_some(0);
            }
            Hit::InputLinks(bus, next) => {
                let f = *self.monitor.frame.read();
                let n = self.destinations(&self.display_patch(&f), &f, bus).len();
                let last = n.saturating_sub(1) / AUDIO_ROWS;
                let page = self.input_pages[bus].unwrap_or(0).min(last);
                self.input_pages[bus] = Some(if next {
                    (page + 1).min(last)
                } else {
                    page.saturating_sub(1)
                });
            }
            Hit::CaptureLive(j) => {
                let bus = usize::from(self.controls.library.read().input_bus[j] != 0);
                self.capture_audio(bus, j);
            }
            Hit::CaptureBody => {
                let preferred = match self.controls.design.read().input.body_excite {
                    crate::input::BodyExciteSource::Aux => [1, 0],
                    _ => [0, 1],
                };
                let histories = self.monitor.histories.read().clone();
                let mut result = Err("No audio buffered");
                for bus in preferred {
                    let Some(history) = histories[bus].as_ref() else {
                        continue;
                    };
                    match history.snapshot() {
                        Ok(pcm) => {
                            let label = if bus == 0 { "Main body" } else { "Aux body" };
                            result = crate::studio::BodyProfile::from_pcm(
                                &pcm,
                                history.rate,
                                label.into(),
                            );
                            if result.is_ok() {
                                break;
                            }
                        }
                        Err(reason) => result = Err(reason),
                    }
                }
                match result {
                    Ok(profile) => {
                        self.history.staged =
                            Some(crate::program::Edit::sound(&self.controls));
                        self.dirty.set(false);
                        *self.controls.edit_body() = Some(Arc::new(profile));
                        self.body_status = None;
                        self.bank_edited(cx);
                        self.history.commit();
                    }
                    Err(reason) => {
                        self.body_status = Some(reason);
                    }
                }
            }
            Hit::ClearBody => {
                let cue = self.controls.solo().map_or(0, |s| FIRST + s);
                if self.controls.library.read().body_at(cue).is_some() {
                    self.history.staged =
                        Some(crate::program::Edit::sound(&self.controls));
                    self.dirty.set(false);
                    *self.controls.edit_body() = None;
                    self.body_status = None;
                    self.bank_edited(cx);
                    self.history.commit();
                }
            }
            Hit::InputAction(InputControl::FreezeRing(bus)) => {
                self.capture_audio(bus, self.last_osc)
            }
            Hit::InputAction(action) => {
                let mut d = self.controls.design.write();
                let inp = &mut d.input;
                match action {
                    InputControl::StereoEnv(b) => {
                        inp.buses[b].stereo_env = !inp.buses[b].stereo_env
                    }
                    InputControl::Trigger(i) => inp.thru = crate::input::ThruMode::TRIGGERS[i],
                    InputControl::GatePitch => inp.gate_pitch = !inp.gate_pitch,
                    InputControl::VocStereo => inp.vocoder_stereo = !inp.vocoder_stereo,
                    _ => return, // Selectors and momentary listen have dedicated gestures.
                }
                drop(d);
                self.bank_edited(cx);
            }
            Hit::ExpressiveSetup => {
                self.history.staged =
                    Some(crate::program::Edit::sound(&self.controls));
                {
                    let mut setup = self.controls.setup.write();
                    setup.amp_mode = crate::performance::AmpMode::Blend;
                    setup.zone = crate::performance::Zone::Lower;
                    setup.touch_persist = 8;
                }
                {
                    let mut d = self.controls.design.write();
                    d.gestures[0].apply_recipe(0); // Bow Swell
                }
                let route = &self.controls.connections[connection(PRESSURE, 1)];
                pleasant_ui::param::set_normalized_once(cx, route.depth.as_ptr(), 1.0);
                pleasant_ui::param::set_normalized_once(cx, route.per_note.as_ptr(), 1.0);
                pleasant_ui::param::set_normalized_once(cx, route.bypass.as_ptr(), 0.0);
                self.bank_edited(cx);
                self.history.commit();
            }
            Hit::ProbExcite(ctrl) => {
                use crate::prob_excite::Target;
                let step = |cur: f32, stops: &[f32]| -> f32 {
                    stops
                        .iter()
                        .copied()
                        .find(|&s| s > cur + 1e-3)
                        .unwrap_or(stops[0])
                };
                self.history.staged =
                    Some(crate::program::Edit::sound(&self.controls));
                {
                    let mut d = self.controls.design.write();
                    let pe = &mut d.prob_excite;
                    match ctrl {
                        ProbExciteControl::Enabled => pe.enabled = !pe.enabled,
                        ProbExciteControl::Target => {
                            let idx = Target::ALL
                                .iter()
                                .position(|&t| t == pe.target)
                                .unwrap_or(0);
                            pe.target = Target::ALL[(idx + 1) % Target::ALL.len()];
                        }
                        ProbExciteControl::Rate => {
                            pe.rate_hz = step(pe.rate_hz, &[1.5, 3.5, 6.0, 10.0, 16.0]);
                        }
                        ProbExciteControl::Probability => {
                            pe.probability = step(pe.probability, &[0.25, 0.50, 0.65, 0.80, 1.0]);
                        }
                        ProbExciteControl::Regularity => {
                            pe.regularity = step(pe.regularity, &[0.0, 0.25, 0.50, 0.75, 1.0]);
                        }
                        ProbExciteControl::Drive => {
                            pe.pressure_drive = step(pe.pressure_drive, &[0.0, 0.40, 0.75, 1.0]);
                        }
                        ProbExciteControl::Quantize => {
                            pe.slide_quantize = step(pe.slide_quantize, &[0.0, 0.35, 0.70, 1.0]);
                        }
                    }
                }
                self.bank_edited(cx);
                self.history.commit();
            }
            Hit::Generator(i) => {
                if let Some(idx) = self.page_gesture() {
                    if i == 4 {
                        let d = self.controls.design.read();
                        let g = &d.gestures[idx];
                        let seed = if !g.formula.text().is_empty() {
                            g.formula.text().to_string()
                        } else {
                            g.spec.to_formula_string()
                        };
                        self.expression = Some((2 + idx, seed));
                    }
                    return;
                }
                let j = self.generator();
                if i == 4 {
                    self.expression = Some((
                        j,
                        self.controls.design.read().generators[j]
                            .formula
                            .text()
                            .into(),
                    ));
                    return;
                }
                let mut d = self.controls.design.write();
                let g = &mut d.generators[j];
                g.sync = !g.sync;
                drop(d);
                self.bank_edited(cx);
            }
            Hit::EnvTarget(row, source) => {
                self.controls.design.write().amp_routing.targets[row].toggle(source);
                self.bank_edited(cx);
            }
            Hit::OscBypass(j) => {
                self.controls.library.write().bypass[j] ^= true;
                self.bank_edited(cx);
            }
            Hit::NoiseBypass => {
                self.controls.design.write().bypass.noise ^= true;
                self.bank_edited(cx);
            }
            Hit::OscModBypass => {
                self.controls.design.write().bypass.osc_mod ^= true;
                self.bank_edited(cx);
            }
            Hit::ResonanceBypass => {
                self.controls.design.write().bypass.resonance ^= true;
                self.bank_edited(cx);
            }
            Hit::OscNoiseColor(osc, color_idx) => {
                self.controls.library.write().noise_color[osc] =
                    crate::assets::NoiseColor::ALL[color_idx];
                self.bank_edited(cx);
            }
            Hit::FilterExpand(j) => {
                self.expanded_filter = j;
            }
            Hit::FilterBypass(j) => {
                let mut design = self.controls.design.write();
                design.bypass.filters[j] = !design.bypass.filters[j];
                drop(design);
                self.bank_edited(cx);
            }
            Hit::FilterDrivePlace(j) => {
                let mut d = self.controls.design.write();
                d.filter_post_drive[j] = !d.filter_post_drive[j];
                drop(d);
                self.bank_edited(cx);
            }
            Hit::OrbitButton(0) => {
                self.selected = None;
                self.set_orbit_latch(false);
                self.set_orbit_manual(None);
                self.orbit_manual_override = false;
                self.record_path = !self.record_path;
                if self.record_path {
                    if !self.compact_orbit() {
                        self.galaxy
                            .borrow_mut()
                            .animate_pitch_to(paint::galaxy::RECORD_TOP_DOWN_PITCH);
                        self.animating.set(true);
                    }
                } else {
                    self.record_start = None;
                    self.record_samples.clear();
                }
            }
            Hit::OrbitButton(1) => {
                if !self.controls.orbit_locks.read().mouse_latch {
                    self.set_orbit_latch(false);
                }
                let manual = crate::studio::pick(self.sound().knobs[199], 6) == 0;
                let mut design = self.controls.design.write();
                design.pad.paused = !manual && !design.pad.paused;
                drop(design);
                if manual {
                    self.set_morphs(cx, Default::default(), None);
                    Value::Knob(199).once(self, cx, 0.2);
                }
                self.bank_edited(cx);
            }
            Hit::OrbitButton(4) => {
                let next = !self.orbit_latch();
                self.set_orbit_latch(next);
                self.selected = None;
                self.record_path = false;
            }
            Hit::OrbitButton(6) => {
                let mut design = self.controls.design.write();
                let closed = !design.pad.closed;
                design.pad.set_closed(closed);
                drop(design);
                self.bank_edited(cx);
            }
            Hit::OrbitButton(7) => {
                let mut design = self.controls.design.write();
                design.pad.per_voice = !design.pad.per_voice;
                drop(design);
                self.bank_edited(cx);
            }
            Hit::OrbitButton(2) => self.orbit_menu = !self.orbit_menu,
            Hit::OrbitButton(3) => {
                self.controls.design.write().pad = Default::default();
                self.centre_orbit(cx);
                self.set_morphs(cx, Default::default(), None);
                self.record_path = false;
                self.record_start = None;
                self.record_samples.clear();
                self.set_orbit_manual(None);
                self.orbit_manual_override = false;
                if !self.compact_orbit() {
                    let mut galaxy = self.galaxy.borrow_mut();
                    galaxy.cancel_pitch_anim();
                    galaxy.camera.reset();
                }
                self.bank_edited(cx);
            }
            Hit::OrbitLock(kind) => {
                let mut locks = self.controls.orbit_locks.write();
                match kind {
                    OrbitLockKind::MouseLatch => locks.mouse_latch = !locks.mouse_latch,
                    OrbitLockKind::OrbitPlayback => locks.orbit_playback = !locks.orbit_playback,
                }
            }
            Hit::OrbitTogglePanel(panel) => match panel {
                OrbitPanel::Presets => {
                    self.orbit_panels.presets = !self.orbit_panels.presets;
                    if !self.orbit_panels.presets {
                        self.browser.searching = false;
                        self.browser.naming = None;
                    } else if self.browser.all_entries().is_empty() {
                        self.browser.refresh();
                    }
                }
                OrbitPanel::Motion => {
                    self.orbit_panels.motion = !self.orbit_panels.motion;
                    if !self.orbit_panels.motion {
                        self.selected = None;
                    }
                }
                OrbitPanel::Biospheres => {
                    self.orbit_panels.biospheres = !self.orbit_panels.biospheres;
                }
                OrbitPanel::LoadParts => {
                    self.orbit_panels.load_parts = !self.orbit_panels.load_parts;
                }
            },
            Hit::OrbitClearSky => {
                self.orbit_menu = false;
                self.orbit_panels.clear = !self.orbit_panels.clear;
                self.orbit_panels.presets = false;
                self.orbit_panels.motion = false;
                self.browser.searching = false;
                self.browser.naming = None;
                self.selected = None;
            }
            Hit::Biosphere(family) => {
                if let Some(i) = self.controls.solo() {
                    let mut bank = self.controls.bank.write();
                    if let Some(scene) = &mut bank.slots[i] {
                        if scene.biosphere != Some(family) {
                            scene.biosphere = Some(family);
                            drop(bank);
                            self.bank_edited(cx);
                        }
                    }
                }
            }
            Hit::OrbitView(false) => self.show_current_solar_system(),
            Hit::OrbitView(true) => self.set_atlas_mode(true),
            Hit::OrbitPresetSort => {
                self.browser.sort_by_brightness = !self.browser.sort_by_brightness;
                self.browser.first = 0;
                self.browser.filter();
            }
            Hit::PresetHeader => {
                if self.page == Page::Orbit && self.orbit_panels.presets {
                    self.orbit_panels.presets = false;
                    self.browser.searching = false;
                    self.browser.naming = None;
                } else {
                    if self.page != Page::Orbit {
                        self.previous = self.page;
                        self.page = Page::Orbit;
                    }
                    self.enter_orbit(Some(true));
                }
            }
            Hit::GalaxyPreset(index) => self.warp_to_galaxy_preset(cx, index),
            Hit::DuplicateFrame | Hit::DeleteFrame => {
                if let Page::Oscillators(osc) = self.page {
                    let mut drawing = self.table_drawing(osc);
                    let n = drawing.cycles.len();
                    let Some(i) = self.overlay_target(osc, n) else {
                        return;
                    };
                    let next = match h {
                        Hit::DuplicateFrame if n < 60 => {
                            drawing.cycles.insert(i + 1, drawing.cycles[i].clone());
                            i + 1
                        }
                        Hit::DeleteFrame if n > 2 => {
                            drawing.cycles.remove(i);
                            i.min(n - 2)
                        }
                        _ => return,
                    };
                    self.assets.error = self.publish_table(osc, drawing).err();
                    if self.assets.error.is_none() {
                        self.assets.frame = next;
                        self.bank_edited(cx);
                    }
                }
            }
            Hit::Wavetable(tool) => {
                if let Page::Oscillators(osc) = self.page {
                    self.table_action(cx, osc, tool);
                }
            }
            Hit::ShapePreset(i) => {
                for (j, n) in shape_points(i).into_iter().enumerate() {
                    Value::Knob(SHAPE + j).once(self, cx, n);
                }
            }
            Hit::Page(Page::Effects)
                if self.page == Page::Effects
                    || self.page == Page::Paths
                        && self
                            .hover
                            .is_some_and(|(x, y)| point_in_rect(x, y, PATH_FX)) =>
            {
                self.set_rack_view(None);
                self.open_page(Page::Effects);
            }
            Hit::Page(Page::Motion(s)) => self.edit_source(s),
            Hit::Page(page) => self.open_page(page),
            Hit::GroupMenu => self.group_menu = true,
            Hit::MorphJump => {
                let slot = self
                    .controls
                    .bank
                    .read()
                    .slots
                    .iter()
                    .position(Option::is_some);
                self.matrix.jump_morphs(slot);
            }
            Hit::Lfo(j, k) => self.lfo_option(cx, j, k),
            Hit::RouteOption(opt) => self.toggle_option(cx, opt),
            Hit::FinishRouting => self.selected = None,
            Hit::Fullscreen => self.controls.editor.toggle_fullscreen(),
            Hit::Theme => {
                prefs().toggle();
            }
            Hit::Solo(i) => {
                if self.controls.bank.read().slots[i].is_some() {
                    let solo = (self.controls.solo() != Some(i)).then_some(i);
                    self.controls.set_solo(solo);
                    self.selected = None;
                    self.record_path = false;
                    if solo.is_none() {
                        self.orbit_panels.biospheres = false;
                    }
                }
            }
            Hit::Arm(i) if self.armed == Some(i) => {
                let sound = self.sound();
                self.controls.bank.write().save(i, &sound);
                self.store_timbre(i);
                // The first capture fixes the family. Re-recording keeps it.
                if let Some(scene) = &mut self.controls.bank.write().slots[i] {
                    if scene.biosphere.is_none() {
                        let traits = crate::biosphere::for_scene(
                            scene,
                            i,
                            &self.controls.design.read(),
                            &self.controls.library.read(),
                        );
                        scene.biosphere = Some(crate::biosphere::automatic(traits));
                    }
                }
                self.controls.set_solo(None);
                self.bank_edited(cx);
                self.disarm();
                self.recall(cx, FIRST + i);
            }
            Hit::Arm(i) => self.arm_scene(i),
            Hit::Cancel if !self.compact_orbit() => {
                // Exit solo independently of an armed row on another editor page.
                self.controls.set_solo(None);
                self.orbit_panels.biospheres = false;
            }
            Hit::Cancel => self.disarm(),
            Hit::Clear => {
                if let Some(i) = self.armed {
                    if self.confirm_clear {
                        self.controls.bank.write().slots[i] = None;
                        self.controls.library.write().snapshots[i] = None;
                        self.controls.set_solo(None);
                        for s in 0..SOURCES.len() {
                            self.remove_route(cx, s, i);
                        }
                        self.bank_edited(cx);
                        self.confirm_clear = false;
                        self.disarm();
                        self.recall(cx, LIVE);
                    } else {
                        self.confirm_clear = true;
                    }
                }
            }
            Hit::Cue(cue) if cue >= FIRST => {
                let i = cue - FIRST;
                if self.controls.bank.read().slots[i].is_none() {
                    self.arm_scene(i);
                } else {
                    self.recall(cx, cue);
                }
            }
            Hit::Cue(cue) => self.recall(cx, cue),
            _ => (),
        }
    }

    fn key_for(&self, over: Option<Hit>) -> Option<Value> {
        match over? {
            Hit::Cue(c) if c >= FIRST && !self.compact_orbit() => Some(Value::Morph(c - FIRST)),
            Hit::Cue(c) if c >= FIRST && self.armed.is_none() && self.controls.solo().is_none() => {
                let i = c - FIRST;
                Some(self.selected.map_or(Value::Morph(i), |s| Value::SceneDepth(s, i)))
            }
            Hit::Value(Value::Morph(i) | Value::SceneDepth(_, i))
                if self.controls.bank.read().slots[i].is_none() =>
            {
                None
            }
            Hit::Value(Value::Morph(_) | Value::SceneDepth(..))
                if self.controls.solo().is_some() =>
            {
                None
            }
            Hit::Value(Value::Morph(i)) => Some(
                self.selected
                    .map_or(Value::Morph(i), |s| Value::SceneDepth(s, i)),
            ),
            Hit::Wave(i) | Hit::Value(Value::Knob(i)) => {
                Some(self.selected.map_or(Value::Knob(i), |s| Value::Depth(s, i)))
            }
            Hit::Value(v) => Some(v),
            Hit::EqPoint(_, i) => self.selected.map(|s| Value::Depth(s, i)),
            Hit::Filter(j) => self.selected.map(|s| Value::Depth(s, FILTER_KEYS[j])),
            _ => None,
        }
    }

    fn filter(&self, cx: &mut EventContext, j: usize, x: f32, y: f32) {
        let (l, t, w, h) = filter_plot(j, self.expanded_filter);
        let cut = FILTER_KEYS[j];
        let frame = self.monitor.frame.read();
        let offset = crate::filters::tracked(&frame.values, j, frame.note) - frame.values[cut];
        drop(frame);
        Value::Knob(cut).set(self, cx, ((x - l) / w - offset).clamp(0., 1.));
        Value::Knob(cut + 1).set(self, cx, (1. - (y - t) / h).clamp(0., 1.));
    }

    fn edit_gesture_bar(
        &self,
        cx: &mut EventContext,
        gesture: usize,
        bar: usize,
        change: impl FnOnce(f32, Rect) -> f32,
    ) {
        let row = gesture_row_index(EXPRESSION_SOURCES[gesture]);
        let mut design = self.controls.design.write();
        let spec = &mut design.gestures[gesture].spec;
        let (value, rect) = match bar {
            0 => (&mut spec.curve, gesture_bar(row, 0)),
            1 => (&mut spec.key_tilt, gesture_bar(row, 1)),
            _ => (&mut spec.slide_mod, gesture_bar(row, 2)),
        };
        *value = change(*value, rect).clamp(0., 1.);
        drop(design);
        self.bank_edited(cx);
    }

    // Resolve the editable value before opening a selector or moving an
    // absolute control. In depth mode reset just the selected assignment.
    fn reset_parameter(&self, cx: &mut EventContext, hit: Hit) -> bool {
        if let Some(key) = self.key_for(Some(hit)) {
            if let Some(j) = voice_osc(key) {
                let mut dial = VoiceDial::new(self, j, 0.);
                let default = dial.key().param(&self.controls).default_normalized_value();
                dial.write(self, cx, default);
                dial.finish(self, cx);
                return true;
            }
            if let Value::Knob(i) = key {
                if let Some(pad) = pads::Pad::find(self.page, self.engines(), self.view_state(), i)
                {
                    for axis in pad.keys {
                        Value::Knob(axis).reset(self, cx);
                    }
                    return true;
                }
            }
            key.reset(self, cx);
            return true;
        }
        match hit {
            Hit::Wheel(i) => self.play_wheel(i, if i == 0 { 0.5 } else { 0. }),
            Hit::OrbitPad => {
                for i in [196, 197] {
                    Value::Knob(i).reset(self, cx);
                }
            }
            Hit::GalaxySpace => {
                let mut galaxy = self.galaxy.borrow_mut();
                galaxy.cancel_pitch_anim();
                galaxy.camera.reset();
            }
            Hit::GestureBar(bar) => {
                let Some(g) = self.page_gesture() else {
                    return false;
                };
                let spec = crate::studio::GestureSpec::default();
                self.edit_gesture_bar(cx, g, bar, |_, _| {
                    [spec.curve, spec.key_tilt, spec.slide_mod][bar]
                });
            }
            Hit::EqPoint(_, i) => Value::Knob(i).reset(self, cx),
            Hit::Filter(j) => {
                for key in [FILTER_KEYS[j], FILTER_KEYS[j] + 1] {
                    Value::Knob(key).reset(self, cx);
                }
            }
            Hit::EnvPoint(start, node) => {
                let (first, last) = [(0, 0), (1, 2), (3, 3)][node];
                for i in first..=last {
                    Value::Knob(start + i).reset(self, cx);
                }
            }
            Hit::Offset(target, v) => {
                self.controls
                    .edit_offsets()
                    .set_row(target, v, crate::unison::baseline(target, v));
                self.bank_edited(cx);
            }
            Hit::Speed(j) => {
                self.controls.edit_curves().rates[j - 2] =
                    crate::modulation::Curves::default().rates[j - 2];
                self.bank_edited(cx);
            }
            Hit::TimingValue(key, field) => self.set_timing(cx, key, field, 0),
            Hit::Via(key) => self.set_via(cx, key, None),
            Hit::Response(key) => {
                let (s, i, scene) = routing::parts(key);
                *self.controls.design.write().map_mut(s, i, scene) = 0;
                self.bank_edited(cx);
            }
            _ => return false,
        }
        true
    }

    fn stop(&mut self, cx: &mut EventContext) {
        let Some(drag) = self.drag.take() else {
            return;
        };
        match drag {
            // Snap to the committed (or restored) order as soon as the pointer
            // is released. No displaced control remains live during easing.
            Drag::Insert { .. } => self.rack_motion.set(None),
            Drag::Wheel(0) => self.play_wheel(0, 0.5),
            Drag::ScListen => self
                .monitor
                .sc_listen
                .store(false, std::sync::atomic::Ordering::Relaxed),
            Drag::Adjust {
                key, started: true, ..
            } => key.end(self, cx),
            Drag::Field(key, _) | Drag::Position(key, ..) => key.end(self, cx),
            Drag::EnvPoint { start, changed, .. } => {
                for (i, on) in changed.into_iter().enumerate() {
                    if on {
                        Value::Knob(start + i).end(self, cx);
                    }
                }
            }
            Drag::Graph(9) => {
                self.record_path = false;
                if let (Some(start), Some(&(last_t, last_xy))) =
                    (self.record_start.take(), self.record_samples.last())
                {
                    let elapsed = start.elapsed().as_secs_f32();
                    if elapsed > last_t + 0.015 {
                        self.record_samples.push((elapsed, last_xy));
                    }
                }
                let samples = std::mem::take(&mut self.record_samples);
                let mut design = self.controls.design.write();
                if samples.len() >= 2 {
                    design.pad.record_timed_stroke(&samples);
                } else {
                    design.pad.finish_draw();
                }
                let count = design.pad.count;
                let secs = design.pad.effective_recorded_secs();
                if count > 1 {
                    design.pad.paused = false;
                }
                drop(design);
                self.set_orbit_manual(None);
                self.orbit_manual_override = false;
                if count > 1 {
                    // Play back in Free mode at the exact recorded duration and timing.
                    Value::Knob(199).once(self, cx, 1.0);
                    if secs > 0. {
                        let speed = crate::studio::free_orbit_speed_for_secs(secs);
                        Value::Knob(200).once(self, cx, speed);
                    }
                    for j in 196..198 {
                        Value::Knob(j).once(self, cx, 0.5);
                    }
                    self.monitor
                        .orbit_phase_reset
                        .fetch_add(1, std::sync::atomic::Ordering::Release);
                    self.bank_edited(cx);
                }
            }
            Drag::Graph(6) => {
                if self.orbit_manual_override {
                    self.orbit_manual_override = false;
                    self.set_orbit_manual(None);
                } else {
                    for j in 196..198 {
                        Value::Knob(j).end(self, cx);
                    }
                }
            }
            Drag::Graph(7) => {
                for j in SHAPE..SHAPE + 9 {
                    Value::Knob(j).end(self, cx);
                }
            }
            Drag::Voices(dial) => dial.finish(self, cx),
            Drag::Pad(pad) => pad.end(self, cx),
            Drag::Eq(drag) => drag.finish(self, cx),
            Drag::Filter(j) => {
                Value::Knob(FILTER_KEYS[j] + 1).end(self, cx);
                Value::Knob(FILTER_KEYS[j]).end(self, cx);
            }
            Drag::Draw(..) => {
                self.assets.drawing = None;
                self.assets.spectrum = None;
            }
            Drag::Route(_) => {
                self.input_cable = None;
                *self.monitor.preview.write() = None;
            }
            Drag::RouteArm { .. } => self.input_cable = None,
            Drag::Offset { changed: true, .. } | Drag::Node(..) | Drag::Bend(..) => {
                self.bank_edited(cx)
            }
            _ => (),
        }
        cx.release();
    }

    fn rename_event(&mut self, cx: &mut EventContext, e: &WindowEvent, x: f32, y: f32) -> bool {
        let Some(rename) = &mut self.rename else {
            return false;
        };
        let slot = rename.slot;
        let r = scene_name(slot);
        let (nx, _, width, _) = r;
        let field_rect = (nx - 3., r.1 + 8., width + 6., r.3 - 16.);
        let cmd = cx.modifiers().command();
        let ctrl = cx.modifiers().contains(Modifiers::CTRL);
        let alt = cx.modifiers().alt();
        let shift = cx.modifiers().shift();
        let select_mod = cmd || ctrl;
        match *e {
            WindowEvent::KeyDown(Code::Enter | Code::NumpadEnter, _) => {
                let trimmed = rename.text.trim().to_owned();
                if !trimmed.is_empty() {
                    if let Some(scene) = &mut self.controls.bank.write().slots[slot] {
                        scene.name = trimmed;
                    }
                }
                self.rename = None;
                self.bank_edited(cx);
            }
            WindowEvent::KeyDown(Code::Escape, _) => self.rename = None,
            WindowEvent::KeyDown(Code::KeyA, _) if select_mod => rename.select_all(),
            WindowEvent::KeyDown(Code::KeyC | Code::KeyX, _) if select_mod => {
                let selected = rename.text[rename.selection()].to_owned();
                let _ = cx.set_clipboard(selected);
                if matches!(e, WindowEvent::KeyDown(Code::KeyX, _)) {
                    rename.replace_selection("");
                }
            }
            WindowEvent::KeyDown(Code::KeyV, _) if select_mod => {
                if let Ok(clip) = cx.get_clipboard() {
                    rename.replace_selection(&clip);
                }
            }
            WindowEvent::KeyDown(Code::Backspace, _) => {
                if cmd {
                    rename.erase_to_edge(true);
                } else if alt || ctrl {
                    rename.erase_word(true);
                } else {
                    rename.erase_char(true);
                }
            }
            WindowEvent::KeyDown(Code::Delete, _) => {
                if cmd {
                    rename.erase_to_edge(false);
                } else if alt || ctrl {
                    rename.erase_word(false);
                } else {
                    rename.erase_char(false);
                }
            }
            WindowEvent::KeyDown(Code::ArrowLeft, _) => {
                if cmd {
                    rename.move_to(0, shift);
                } else if alt || ctrl {
                    let next = rename.prev_word(rename.cursor);
                    rename.move_to(next, shift);
                } else if !shift && rename.cursor != rename.anchor {
                    let start = rename.selection().start;
                    rename.move_to(start, false);
                } else {
                    let next = rename.prev_char(rename.cursor);
                    rename.move_to(next, shift);
                }
            }
            WindowEvent::KeyDown(Code::ArrowRight, _) => {
                if cmd {
                    let end = rename.text.len();
                    rename.move_to(end, shift);
                } else if alt || ctrl {
                    let next = rename.next_word(rename.cursor);
                    rename.move_to(next, shift);
                } else if !shift && rename.cursor != rename.anchor {
                    let end = rename.selection().end;
                    rename.move_to(end, false);
                } else {
                    let next = rename.next_char(rename.cursor);
                    rename.move_to(next, shift);
                }
            }
            WindowEvent::KeyDown(Code::Home | Code::ArrowUp, _) => rename.move_to(0, shift),
            WindowEvent::KeyDown(Code::End | Code::ArrowDown, _) => {
                let end = rename.text.len();
                rename.move_to(end, shift);
            }
            WindowEvent::CharInput(ch)
                if !cmd && !ctrl && !alt && (ch.is_ascii_graphic() || ch == ' ') =>
            {
                let mut buf = [0u8; 4];
                rename.replace_selection(ch.encode_utf8(&mut buf));
            }
            WindowEvent::MouseDoubleClick(MouseButton::Left) if point_in_rect(x, y, field_rect) => {
                rename.select_all();
            }
            WindowEvent::MouseDown(MouseButton::Left) if point_in_rect(x, y, field_rect) => {
                rename.place_cursor_at_x(x - nx);
            }
            WindowEvent::KeyDown(..) | WindowEvent::KeyUp(..) | WindowEvent::CharInput(_) => (),
            WindowEvent::MouseDown(_) | WindowEvent::FocusOut => {
                self.rename = None;
                return false;
            }
            _ => return false,
        }
        true
    }

    pub(super) fn play_wheel(&self, index: usize, n: f32) {
        self.monitor.wheels.lock()[index] = Some(n.clamp(0., 1.));
        (self.wake)();
    }

    fn wheel_at(&self, index: usize, y: f32) {
        let (_, top, _, h) = wheel_rect(index);
        self.play_wheel(index, 1. - (y - top - 5.) / (h - 10.));
    }

    pub(super) fn handle(
        &mut self,
        cx: &mut EventContext,
        e: &WindowEvent,
        x: f32,
        y: f32,
    ) -> bool {
        let expr_row_y = self.expression_row_y();
        if let Some((j, text)) = &mut self.expression {
            match *e {
                WindowEvent::MouseDown(MouseButton::Left) => {
                    if let Some(ci) = (0..FORMULA_CHIPS.len())
                        .find(|&ci| point_in_rect(x, y, formula_chip(expr_row_y, ci)))
                    {
                        let tok = FORMULA_CHIPS[ci];
                        if text.len() + tok.len() <= 128 {
                            text.push_str(tok);
                        }
                        return true;
                    }
                    self.expression = None;
                }
                WindowEvent::KeyDown(Code::Enter | Code::NumpadEnter, _) => {
                    if let Ok(f) = crate::formula::Formula::compile(text) {
                        let mut d = self.controls.design.write();
                        if *j < 2 {
                            let g = &mut d.generators[*j];
                            g.formula = f;
                            g.mode = 5;
                        } else {
                            let g = &mut d.gestures[*j - 2];
                            g.formula = f;
                            g.mode = crate::studio::ExpressionMode::Formula;
                        }
                        drop(d);
                        self.expression = None;
                        self.bank_edited(cx);
                    }
                }
                WindowEvent::KeyDown(Code::Backspace, _) => {
                    text.pop();
                }
                WindowEvent::KeyDown(Code::Escape, _) => self.expression = None,
                WindowEvent::CharInput(ch) if ch.is_ascii_graphic() || ch == ' ' => {
                    if text.len() < 128 {
                        text.push(ch.to_ascii_lowercase());
                    }
                }
                WindowEvent::KeyDown(..) | WindowEvent::KeyUp(..) | WindowEvent::CharInput(_) => (),
                WindowEvent::MouseDown(_) | WindowEvent::FocusOut => self.expression = None,
                _ => return false,
            }
            return true;
        }
        if self.rename_event(cx, e, x, y) {
            return true;
        }
        if matches!(
            e,
            WindowEvent::MouseDown(..) | WindowEvent::FocusOut | WindowEvent::MouseLeave
        ) {
            self.recent_scroll = None;
        }
        if matches!(e, WindowEvent::MouseMove(..) | WindowEvent::MouseLeave) {
            self.assets.hovered_frame = match self.page {
                Page::Oscillators(osc @ 0..=2)
                    if self.drag.is_none()
                        && !self.orbit_expanded
                        && !matches!(e, WindowEvent::MouseLeave)
                        && self.engines()[osc] == Kind::Table =>
                {
                    if self.frame_action_at(osc, x, y).is_some() {
                        self.assets.hovered_frame
                    } else if point_in_rect(x, y, FRAME_STRIP) {
                        Some((osc, frame_index(x, self.frame_count(osc))))
                    } else {
                        None
                    }
                }
                _ => None,
            };
        }
        // A scroll or release can reach the destination before the next move
        // event. Hit-test it in routing mode once the drag threshold is met.
        if let Some(Drag::RouteArm { source, start }) = self.drag {
            if matches!(
                e,
                WindowEvent::MouseMove(..)
                    | WindowEvent::MouseScroll(..)
                    | WindowEvent::MouseUp(MouseButton::Left)
            ) && (x - start.0).hypot(y - start.1) >= 5.
            {
                self.drag = Some(Drag::Route(source));
            }
        }
        let over = self.hit_at(x, y);
        if self.drag.is_none() {
            self.keyboard.event(cx, e, piano(self.key_bounds()), x, y);
        }
        if matches!(e, WindowEvent::MouseDown(..) | WindowEvent::MouseMove(..)) {
            self.hover = Some((x, y));
        }
        let modifiers = cx.modifiers();
        let fine = modifiers.shift();
        let reset = modifiers.command() || modifiers.contains(Modifiers::CTRL);
        match *e {
            WindowEvent::MouseDown(MouseButton::Left) => {
                self.stop(cx);
                cx.focus();
                if self.assets.error.is_some() {
                    self.assets.error = None;
                }
                if over != Some(Hit::Clear) {
                    self.confirm_clear = false;
                }
                if reset && over.is_some_and(|hit| self.reset_parameter(cx, hit)) {
                    return true;
                }
                let defer_bank_menu = self.orbit_expanded && over == Some(Hit::PresetBank);
                if !defer_bank_menu {
                    if let Some(menu) = over.and_then(|h| self.menu_for(h, x, y)) {
                        self.menu = Some(menu);
                        return true;
                    }
                }
                if let (Some(Hit::Frame(i)), Page::Oscillators(osc @ 0..=2)) = (over, self.page) {
                    self.assets.frame = i;
                    self.drag = Some(Drag::Frames(self.frame_count(osc)));
                } else if let Some(Hit::Insert(slot)) = over {
                    let layout = self.rack_layout();
                    let scroll = layout.clamp_scroll(self.rack_scroll);
                    let grab = y - layout.row_rect(slot, scroll).1;
                    self.drag = Some(Drag::Insert {
                        slot,
                        grab,
                        start_y: y,
                        moved: false,
                    });
                } else if over == Some(Hit::InputAction(InputControl::ScListen)) {
                    self.monitor
                        .sc_listen
                        .store(true, std::sync::atomic::Ordering::Relaxed);
                    self.drag = Some(Drag::ScListen);
                } else if let Some(key) = self.key_for(over) {
                    if let Some(j) = voice_osc(key) {
                        self.drag_axis.reset((x, y));
                        self.drag = Some(Drag::Voices(VoiceDial::new(self, j, y)));
                        cx.capture();
                        return true;
                    }
                    if let Value::Knob(i) = key {
                        if let Some((_, crate::effects::POWER)) = eq_parameter(i) {
                            let next = if key.value(self) > 0. { 0. } else { 1. };
                            key.once(self, cx, next);
                            return true;
                        }
                        if let Some((unit, crate::effects::POWER)) = crate::effects::parameter(i) {
                            let next = if key.value(self) > 0. { 0. } else { 1. };
                            key.once(self, cx, next);
                            if next > 0. {
                                self.rack_open[unit] = true;
                                let layout = self.rack_layout();
                                let slot = self.controls.view_design().order.slot(unit);
                                self.rack_scroll = layout.ensure_visible(self.rack_scroll, slot);
                            } else {
                                let p = self.sound();
                                let design = self.controls.view_design();
                                if !Self::rack_unit_modulated(&p, &design, unit) {
                                    self.rack_open[unit] = false;
                                }
                                self.clamp_rack_scroll();
                            }
                            self.rack_motion.set(None);
                            return true;
                        }
                        if self.page == Page::Effects && (SHAPE..SHAPE + 9).contains(&i) && !fine {
                            for key in SHAPE..SHAPE + 9 {
                                Value::Knob(key).start(self, cx);
                            }
                            self.plot_edit(cx, 7, x, y);
                            self.drag = Some(Drag::Graph(7));
                            cx.capture();
                            return true;
                        }
                        let span = match self.page {
                            Page::Library if i == GLIDE => {
                                Some((GLIDE_BAR.0 + 14., GLIDE_BAR.2 - 28.))
                            }
                            Page::Noise(_) => noise_bars()
                                .find(|&(k, _)| k == i)
                                .map(|(_, r)| (r.0 + 3., r.2 - 6.)),
                            Page::Paths if i == AUX && point_in_rect(x, y, feed_level()) => {
                                let (left, _, width, _) = feed_level();
                                Some((left + 3., width - 6.))
                            }
                            Page::Unison(j) => (0..3)
                                .find(|&row| {
                                    crate::unison::SpreadRow::Osc {
                                        osc: j,
                                        row,
                                        stack: false,
                                    }
                                    .key()
                                        == i
                                        && y >= spread_row(row).1 + 28.
                                })
                                .map(|row| {
                                    let (left, _, width, _) = spread_row(row);
                                    (left + 7., width - 14.)
                                }),
                            Page::Oscillators(j) if i == OSC_TRACK[j] => {
                                Some((OSC_TRACK_BAR.0 + 3., OSC_TRACK_BAR.2 - 6.))
                            }
                            Page::Oscillators(j) if i == POSITIONS[j] => {
                                let kind = self.engines()[j];
                                let r = position_slider(kind);
                                point_in_rect(x, y, r).then(|| {
                                    if kind == Kind::Table {
                                        frame_span(self.frame_count(j))
                                    } else {
                                        (r.0 + 3., r.2 - 6.)
                                    }
                                })
                            }
                            Page::Oscillators(j) if i == OSC_SYMMETRY[j] => {
                                Some((OSC_SYMMETRY_BAR.0 + 3., OSC_SYMMETRY_BAR.2 - 6.))
                            }
                            Page::Oscillators(j)
                                if i == scan(j) + 1 && point_in_rect(x, y, SCAN_PLOT) =>
                            {
                                Some((SCAN_PLOT.0, SCAN_PLOT.2))
                            }
                            Page::Oscillators(j)
                                if self.engines()[j].player()
                                    && !(self.orbit_menu && point_in_rect(x, y, ORBIT_MENU))
                                    && point_in_rect(
                                        x,
                                        y,
                                        sample_wave_rect(self.view_state().cloud[j]),
                                    ) =>
                            {
                                let w = sample_wave_rect(self.view_state().cloud[j]);
                                Some((w.0, w.2))
                            }
                            _ => None,
                        };
                        if let Some((left, width)) = span.filter(|_| !fine) {
                            let initial = ((x - left) / width).clamp(0., 1.);
                            key.start(self, cx);
                            key.set(self, cx, initial);
                            self.drag_axis.reset((x, y));
                            self.drag = Some(Drag::Position(key, left, width, initial));
                            cx.capture();
                            return true;
                        }
                        if let Some(pad) =
                            pads::Pad::find(self.page, self.engines(), self.view_state(), i)
                        {
                            pad.begin(self, cx);
                            pad.drag(self, cx, x, y);
                            self.drag = Some(Drag::Pad(pad));
                            cx.capture();
                            return true;
                        }
                        if let Some(field) =
                            fields::Field::find(self.page, self.engines(), i).filter(|_| !fine)
                        {
                            key.start(self, cx);
                            key.set(self, cx, field.value(x));
                            self.drag = Some(Drag::Field(key, field));
                            cx.capture();
                            return true;
                        }
                    }
                    // Matrix cells name their own source, even in depth mode.
                    if let Some(Hit::Value(Value::SceneDepth(s, _) | Value::Depth(s, _))) = over {
                        if self.selected.is_some() {
                            self.select_source(s);
                        } else {
                            self.last_source = s;
                        }
                    }
                    if matches!(key, Value::SceneDepth(..) | Value::Depth(..)) {
                        self.matrix.select(key);
                    }
                    self.drag_axis.reset((x, y));
                    self.drag = Some(Drag::Adjust {
                        key,
                        last: (x, y),
                        n: key.value(self),
                        started: false,
                    });
                } else {
                    match over {
                        Some(Hit::EqPoint(bus, i)) => {
                            self.drag = Some(Drag::Eq(eq::DragPoint::new(
                                self,
                                bus,
                                i,
                                eq::graph_rect(bus),
                                x,
                                y,
                            )))
                        }
                        Some(Hit::GestureBar(bar_idx)) => {
                            if let Some(g_idx) = self.page_gesture() {
                                if !fine {
                                    self.edit_gesture_bar(cx, g_idx, bar_idx, |_, r| {
                                        (x - r.0) / r.2
                                    });
                                }
                                self.drag_axis.reset((x, y));
                                self.drag = Some(Drag::GestureBar(g_idx, bar_idx));
                            }
                        }
                        Some(Hit::Speed(j)) => {
                            if self.controls.view_design().curves.shapes[j - 2].division != 0 {
                                return true;
                            }
                            self.drag_axis.reset((x, y));
                            self.drag = Some(Drag::Speed(
                                j,
                                self.controls.view_design().curves.rates[j - 2],
                            ))
                        }
                        Some(Hit::Solo(slot)) if !self.compact_orbit() => {
                            if fine && self.controls.solo().is_none() {
                                self.drag = Some(Drag::Graph(slot));
                            } else {
                                self.drag = Some(Drag::Planet {
                                    slot,
                                    start: (x, y),
                                });
                            }
                        }
                        Some(Hit::MotionGraph | Hit::OrbitPad) => {
                            let action = match over {
                                Some(Hit::MotionGraph) => 8,
                                _ if self.record_path => {
                                    self.controls.design.write().pad.clear_path();
                                    self.record_start = Some(std::time::Instant::now());
                                    self.record_samples.clear();
                                    9
                                }
                                _ if fine => self.near_node(x, y).unwrap_or_else(|| {
                                    let pad = self.controls.design.read().pad;
                                    if !self.compact_orbit() {
                                        self.galaxy
                                            .borrow()
                                            .nearest_path_node_3d(WIDE_ORBIT, &pad, x, y)
                                            .map_or(10, |i| 11 + i)
                                    } else {
                                        pad.path
                                            .iter()
                                            .take(pad.count as usize)
                                            .enumerate()
                                            .min_by_key(|(_, v)| {
                                                let (a, b) = orbit_screen(self.orbit_graph(), **v);
                                                (x - a).hypot(y - b) as u32
                                            })
                                            .map_or(10, |(i, _)| 11 + i)
                                    }
                                }),
                                _ => {
                                    if self.orbit_has_playback() {
                                        self.orbit_manual_override = true;
                                    } else {
                                        self.orbit_manual_override = false;
                                        self.begin_orbit(cx);
                                    }
                                    6
                                }
                            };
                            self.drag = Some(Drag::Graph(action));
                            self.plot_edit(cx, action, x, y);
                        }
                        Some(Hit::AtlasGalaxy(idx)) => {
                            self.drag = Some(Drag::GalaxyToKey {
                                bank_index: idx,
                                start: (x, y),
                                dragged: false,
                                source: GalaxyDragSource::Atlas,
                            });
                        }
                        Some(Hit::PresetBank) if self.orbit_expanded => {
                            self.drag = Some(Drag::GalaxyToKey {
                                bank_index: self.active_bank_index(),
                                start: (x, y),
                                dragged: false,
                                source: GalaxyDragSource::BankSelector,
                            });
                        }
                        Some(Hit::OrbitView(true)) if self.orbit_expanded => {
                            self.drag = Some(Drag::GalaxyToKey {
                                bank_index: self.active_bank_index(),
                                start: (x, y),
                                dragged: false,
                                source: GalaxyDragSource::GalaxyButton,
                            });
                        }
                        Some(Hit::GalaxySpace) => {
                            self.drag = Some(Drag::GalaxyCamera { last: (x, y) });
                        }
                        Some(Hit::Pencil) => {
                            if let Page::Oscillators(osc) = self.page {
                                self.assets.error = None;
                                self.assets.drawing = Some(self.table_drawing(osc));
                                self.assets.frame %=
                                    self.assets.drawing.as_ref().unwrap().cycles.len();
                                self.assets.spectrum = None;
                                let xy = self.assets.coordinate(x, y);
                                self.assets.stroke(xy, xy);
                                self.drag = Some(Drag::Draw(osc, xy));
                            }
                        }
                        Some(Hit::Curve(j)) => self.curve_down(cx, j, x, y, false),
                        Some(Hit::Offset(target, voice)) => {
                            self.drag_axis.reset((x, y));
                            self.drag = Some(Drag::Offset {
                                target,
                                voice,
                                changed: false,
                            })
                        }
                        Some(Hit::Wheel(i)) => {
                            self.drag = Some(Drag::Wheel(i));
                            self.wheel_at(i, y);
                        }
                        Some(Hit::Source(s)) => {
                            self.input_cable = (self.page.inputs() && matches!(s, MAIN_MOD | AUX_MOD))
                                .then(|| audio_bus_handle(s - MAIN_MOD))
                                .filter(|&r| point_in_rect(x, y, r));
                            self.drag = Some(Drag::RouteArm {
                                source: s,
                                start: (x, y),
                            })
                        }
                        Some(Hit::EnvPoint(start, node)) => {
                            let p = self.sound();
                            self.drag = Some(Drag::EnvPoint {
                                start,
                                node,
                                at: (x, y),
                                initial: std::array::from_fn(|i| p.knobs[env_edit_key(&p.knobs, start + i)]),
                                changed: [false; 4],
                            });
                        }
                        Some(Hit::Filter(j)) => {
                            if self.controls.solo().is_none() {
                                self.edit_live(cx);
                                for key in [FILTER_KEYS[j], FILTER_KEYS[j] + 1] {
                                    param::begin(
                                        cx,
                                        self.controls.live[CHANNEL[key]].knob.as_ptr(),
                                    );
                                }
                            }
                            self.filter(cx, j, x, y);
                            self.drag = Some(Drag::Filter(j));
                        }
                        Some(h) => self.action(cx, h),
                        None => {
                            self.selected = None;
                            // Clicking negative space outside the selected planet (and not on
                            // another planet or inside open Orbit HUD/drawer padding) exits solo.
                            let in_overlay = (!self.orbit_panels.clear
                                && point_in_rect(x, y, ORBIT_VIEW_HUD))
                                || (self.orbit_panels.presets
                                    && point_in_rect(x, y, ORBIT_PRESET_DRAWER))
                                || (self.orbit_panels.biospheres
                                    && point_in_rect(x, y, BIOSPHERE_LIST));
                            if !self.compact_orbit()
                                && self.controls.solo().is_some()
                                && point_in_rect(x, y, WIDE_ORBIT)
                                && !in_overlay
                            {
                                self.controls.set_solo(None);
                                self.orbit_panels.biospheres = false;
                            }
                        }
                    }
                }
                if self.drag.is_some() {
                    cx.capture();
                }
            }
            WindowEvent::MouseDown(MouseButton::Right) if self.drag.is_none() => {
                if let Some(Hit::LoadPart(bit)) = over {
                    self.browser.load_parts = 1 << bit;
                } else if let Some(Hit::FilterTag(bit)) = over {
                    self.browser.filter_tags = 1 << bit;
                    self.browser.first = 0;
                    self.browser.filter();
                } else if let Some(Hit::Preset(i)) = over {
                    self.browser.tag_target = self
                        .browser
                        .entries
                        .get(self.browser.first + i)
                        .map(|e| e.key.clone());
                } else if let Some(Hit::TimingValue(k, field)) = over {
                    self.set_timing(cx, k, field, 0);
                } else if let Some(Hit::Via(k)) = over {
                    self.set_via(cx, k, None);
                } else if let Some(Hit::Curve(j)) = over {
                    self.curve_down(cx, j, x, y, true);
                } else if !self.compact_orbit() && matches!(over, Some(Hit::Solo(_))) {
                    if let Some(Hit::Solo(i)) = over.filter(|_| self.controls.solo().is_none()) {
                        let mut design = self.controls.design.write();
                        design.pad.disabled[i] = !design.pad.disabled[i];
                        drop(design);
                        self.bank_edited(cx);
                    }
                } else if over == Some(Hit::OrbitPad) {
                    if let Some(i) = self.near_node(x, y) {
                        let mut d = self.controls.design.write();
                        d.pad.disabled[i] = !d.pad.disabled[i];
                        drop(d);
                        self.bank_edited(cx);
                    } else if !self.compact_orbit() {
                        self.drag = Some(Drag::GalaxyCamera { last: (x, y) });
                        cx.capture();
                    }
                } else if self.orbit_expanded
                    && matches!(over, Some(Hit::GalaxySpace | Hit::GalaxyPreset(_)))
                {
                    self.drag = Some(Drag::GalaxyCamera { last: (x, y) });
                    cx.capture();
                } else if let Some(key @ Value::SceneDepth(s, i)) = self.key_for(over) {
                    self.matrix.select(key);
                    self.remove_route(cx, s, i);
                } else if let Some(key @ Value::Depth(..)) = self.key_for(over) {
                    self.matrix.select(key);
                    key.once(self, cx, 0.5);
                } else {
                    self.selected = None;
                }
            }
            WindowEvent::MouseDown(MouseButton::Middle)
                if self.drag.is_none()
                    && self.orbit_expanded && self.controls.solo().is_none()
                    && point_in_rect(x, y, self.orbit_panels.sky_bounds(self.browsing_galaxy())) =>
            {
                self.drag = Some(Drag::GalaxyCamera { last: (x, y) });
                cx.capture();
            }
            WindowEvent::MouseMove(..) => match self.drag {
                Some(Drag::Planet {start,..}) if (start.0-x).hypot(start.1-y)>5. => {
                    // Leaving the click slop cancels solo even if the pointer comes back.
                    if self.controls.solo().is_none() {
                        self.drag=Some(Drag::GalaxyCamera {last:(x,y)});
                    } else {
                        self.stop(cx);
                    }
                }
                Some(Drag::Insert {
                    slot,
                    grab,
                    start_y,
                    moved,
                }) => {
                    let moved = moved || (y - start_y).abs() >= 5.;
                    self.drag = Some(Drag::Insert {
                        slot,
                        grab,
                        start_y,
                        moved,
                    });
                }
                Some(Drag::GalaxyCamera { last }) => {
                    let mut galaxy = self.galaxy.borrow_mut();
                    galaxy.cancel_pitch_anim();
                    galaxy.camera.orbit_by(x - last.0, y - last.1);
                    self.drag = Some(Drag::GalaxyCamera { last: (x, y) });
                }
                Some(Drag::GalaxyToKey {
                    bank_index,
                    start,
                    dragged,
                    source,
                }) => {
                    let dragged = dragged || (x - start.0).hypot(y - start.1) >= 6.;
                    self.drag = Some(Drag::GalaxyToKey {
                        bank_index,
                        start,
                        dragged,
                        source,
                    });
                }
                Some(Drag::Offset {
                    target,
                    voice,
                    changed,
                }) => {
                    let delta = self.drag_axis.step(x, y);
                    if delta != 0. {
                        let mut offsets = self.controls.edit_offsets();
                        let prev = offsets.coeff(target, voice);
                        let scale = match target {
                            crate::unison::SpreadRow::Osc { row, .. } => offset_travel(row),
                            _ => 14.,
                        };
                        offsets.set_row(
                            target,
                            voice,
                            prev + delta / scale * if fine { 0.1 } else { 1. },
                        );
                        self.drag = Some(Drag::Offset {
                            target,
                            voice,
                            changed: changed || prev != offsets.coeff(target, voice),
                        });
                    }
                }
                Some(Drag::EnvPoint {
                    start,
                    node,
                    at,
                    initial,
                    mut changed,
                }) => {
                    let r = env_plot(env_index(start).unwrap());
                    let dx = (x - at.0) / (0.24 * (r.2 - 12.));
                    let dy = (at.1 - y) / (r.3 - 13.);
                    let mut write = |i: usize, delta: f32| {
                        if delta.abs() < 0.01 && !changed[i] {
                            return;
                        }
                        let key = Value::Knob(start + i);
                        if !changed[i] {
                            key.start(self, cx);
                            changed[i] = true;
                        }
                        let delta = if fine { 0.1 * delta } else { delta };
                        key.set(self, cx, (initial[i] + delta).clamp(0., 1.));
                    };
                    match node {
                        0 => write(0, dx),
                        1 => {
                            write(1, dx);
                            write(2, dy);
                        }
                        _ => write(3, -dx),
                    }
                    self.drag = Some(Drag::EnvPoint {
                        start,
                        node,
                        at,
                        initial,
                        changed,
                    });
                }
                Some(Drag::Voices(mut dial)) => {
                    let raw = self.drag_axis.step(x, y);
                    let delta = raw / if fine { 48. } else { 10. };
                    dial.y = y;
                    dial.step(self, cx, delta);
                    self.drag = Some(Drag::Voices(dial));
                }
                Some(Drag::Field(key, field)) => key.set(self, cx, field.value(x)),
                Some(Drag::Position(key, left, width, n)) => {
                    let delta = self.drag_axis.step(x, y);
                    if delta != 0. {
                        let next = (n + delta / width.max(1.)).clamp(0., 1.);
                        key.set(self, cx, next);
                        self.drag = Some(Drag::Position(key, left, width, next));
                    }
                }
                Some(Drag::Graph(action)) => self.plot_edit(cx, action, x, y),
                Some(Drag::Adjust {
                    key,
                    last,
                    n,
                    started,
                }) => {
                    // Allow a little hand movement on a click-to-cue row.
                    if !started && matches!(key, Value::Morph(_))
                        && (x - last.0).hypot(y - last.1) < 4.
                    {
                        return true;
                    }
                    if self.drag_axis.last != last {
                        self.drag_axis.reset(last);
                    }
                    let delta = self.drag_axis.step(x, y);
                    if delta != 0. {
                        if !started {
                            key.start(self, cx);
                        }
                        let step = match (key, fine) {
                            (Value::Knob(1 | 6 | 43), true) => 1. / 4800.,
                            (_, true) => 0.00055,
                            _ => 0.0055,
                        };
                        let dir = if key == Value::Fade { -1. } else { 1. };
                        let n = (n + delta * step * dir).clamp(0., 1.);
                        let value = if !fine && matches!(key, Value::Knob(1 | 6 | 43)) {
                            (n * 48.).round() / 48.
                        } else {
                            n
                        };
                        key.set(self, cx, value);
                        self.drag = Some(Drag::Adjust {
                            key,
                            last: (x, y),
                            n,
                            started: true,
                        });
                    } else {
                        self.drag = Some(Drag::Adjust {
                            key,
                            last: (x, y),
                            n,
                            started,
                        });
                    }
                }
                Some(Drag::GestureBar(g, bar)) => {
                    let delta = self.drag_axis.step(x, y);
                    if delta != 0. {
                        self.edit_gesture_bar(cx, g, bar, |n, r| {
                            n + delta * if fine { 0.1 } else { 1. } / r.2
                        });
                    }
                }
                Some(Drag::Speed(j, v)) => {
                    let raw = self.drag_axis.step(x, y);
                    if raw != 0. {
                        let delta = (if j >= 4 { -raw } else { raw }) / speed_bar(j).2;
                        let rate = (v + delta * if fine { 0.1 } else { 1. }).clamp(0., 1.);
                        self.controls.edit_curves().rates[j - 2] = rate;
                        self.drag = Some(Drag::Speed(j, rate));
                        self.bank_edited(cx);
                    }
                }
                Some(Drag::Draw(osc, last)) => {
                    let xy = self.assets.coordinate(x, y);
                    self.assets.stroke(last, xy);
                    self.drag = Some(Drag::Draw(osc, xy));
                }
                Some(Drag::Node(j, i)) => {
                    let (l, t, w, h) = curve(j);
                    let mut px = (x - l) / w;
                    let mut py = 1. - 2. * (y - t) / h;
                    if fine {
                        px = (px * 16.).round() / 16.;
                        py = (py * 8.).round() / 8.;
                    }
                    let mut l = self.controls.edit_curve(j);
                    if j >= 4 && i + 1 == l.count {
                        py = -1.;
                    }
                    l.move_point(i, px, py);
                }
                Some(Drag::Bend(j, i, start, n)) => {
                    let mut l = self.controls.edit_curve(j);
                    let sign = (l.points[i + 1].y - l.points[i].y).signum();
                    l.points[i].bend = (n + sign * (y - start) / 35.).clamp(-1., 1.);
                }
                Some(Drag::Wheel(i)) => self.wheel_at(i, y),
                Some(Drag::Frames(count)) => self.assets.frame = frame_index(x, count),
                Some(Drag::Pad(pad)) => pad.drag(self, cx, x, y),
                Some(Drag::Eq(mut drag)) => {
                    drag.update(self, cx, x, y, fine);
                    self.drag = Some(Drag::Eq(drag));
                }
                Some(Drag::Filter(j)) => self.filter(cx, j, x, y),
                Some(Drag::Route(s)) => {
                    let preview = self.preview_target(s, over);
                    *self.monitor.preview.write() = preview;
                }
                _ => (),
            },
            WindowEvent::MouseUp(MouseButton::Left) => {
                if let Some(Drag::Adjust { key: Value::Morph(i), started: false, .. }) = self.drag {
                    if over == Some(Hit::Cue(FIRST + i)) {
                        self.action(cx, Hit::Cue(FIRST + i));
                    }
                }
                if let Some(Drag::Planet { slot, start }) = self.drag {
                    if (start.0 - x).hypot(start.1 - y) <= 5. && over == Some(Hit::Solo(slot)) {
                        self.action(cx, Hit::Solo(slot));
                    }
                }
                if let Some(Drag::GalaxyToKey {
                    bank_index,
                    start,
                    dragged,
                    source,
                }) = self.drag
                {
                    if let Some(bank) = self.browser.banks.get(bank_index).cloned() {
                        let bounds = self.key_bounds();
                        if dragged && point_in_rect(x, y, bounds) {
                            let target = ((x - bounds.0) / bounds.2).clamp(0., 1.);
                            let note = piano(bounds).note_at(x, y);
                            self.browser.choose_bank(bank_index);
                            self.set_atlas_mode(false);
                            if let Some((entry, _)) =
                                self.browser.pick_preset_by_brightness(&bank, target)
                            {
                                let accent = self
                                    .galaxy
                                    .borrow()
                                    .galaxy_profile(&bank)
                                    .map_or(paint::AQUA, |g| g.primary_hue);
                                let dir = [(target - 0.5) * 2., 0.35, -1.6];
                                self.history.staged = Some(crate::program::Edit::sound(&self.controls));
                                self.dirty.set(false);
                                self.load_preset_entry(cx, entry, Some((dir, accent)), None);
                                if self.dirty.get() {
                                    self.history.commit();
                                }
                                self.history.staged = None;
                                if let Some(n) = note {
                                    self.monitor.keyboard.audition(Some(n));
                                    self.audition_until.set(Some(
                                        std::time::Instant::now()
                                            + std::time::Duration::from_millis(450),
                                    ));
                                    (self.wake)();
                                }
                            } else {
                                self.ensure_galaxy_neighbors();
                            }
                        } else if !dragged {
                            match source {
                                GalaxyDragSource::Atlas => {
                                    self.browser.choose_bank(bank_index);
                                    self.set_atlas_mode(false);
                                }
                                GalaxyDragSource::BankSelector => {
                                    if let Some(menu) =
                                        self.menu_for(Hit::PresetBank, start.0, start.1)
                                    {
                                        self.menu = Some(menu);
                                    }
                                }
                                GalaxyDragSource::GalaxyButton => {
                                    self.set_atlas_mode(true);
                                }
                            }
                        }
                    }
                }
                if let Some(Drag::Adjust { key: Value::Knob(AMP_LINK), started: false, n, .. }) = self.drag {
                    if over == Some(Hit::Value(Value::Knob(AMP_LINK))) {
                        Value::Knob(AMP_LINK).once(self, cx, if n >= 0.5 { 0. } else { 1. });
                    }
                }
                if let Some(Drag::Insert {
                    slot: from, moved, ..
                }) = self.drag
                {
                    if moved {
                        let layout = self.rack_layout();
                        let scroll = layout.clamp_scroll(self.rack_scroll);
                        if let Some(to) = layout.drop_slot(scroll, x, y).filter(|&to| to != from) {
                            self.controls.edit_order().move_to(from, to);
                            self.bank_edited(cx);
                        }
                    } else {
                        let unit = self.controls.view_design().order.ids()[from];
                        self.toggle_rack_unit(unit);
                    }
                }
                if let Some(Drag::Draw(osc, _)) = self.drag {
                    self.assets.spectrum = None;
                    if let Some(drawing) = self.assets.drawing.take() {
                        self.assets.error = self.publish_table(osc, drawing).err();
                        self.bank_edited(cx);
                    }
                }
                if let Some(Drag::RouteArm { source: s, .. }) = self.drag {
                    if over == Some(Hit::Source(s)) {
                        if matches!(self.page, Page::Motion(_)) && x < 0. {
                            self.edit_source(s);
                        } else if self.selected == Some(s) {
                            self.selected = None;
                        } else {
                            self.select_source(s);
                        }
                    }
                }
                if let Some(Drag::Route(s)) = self.drag {
                    if let Some(Hit::Via(k)) = over {
                        self.set_via(cx, k, Some(s));
                    } else if let Some(preview) = self.preview_target(s, over) {
                        match preview {
                            Preview::Sound(_, i, depth) => {
                                self.matrix.select(Value::Depth(s, i));
                                if self.controls.design.read().modifiers.get(s, i)
                                    & crate::modulation::MUTE
                                    != 0
                                {
                                    self.active_action(cx, Hit::Silence(Value::Depth(s, i)));
                                }
                                let sound = self.sound();
                                if depth.is_some() || sound.depth[s][i].abs() < 1e-5 {
                                    Value::Depth(s, i).once(
                                        self,
                                        cx,
                                        0.5 + depth.unwrap_or_else(|| sound.drop_depth(i)) * 0.5,
                                    );
                                }
                            }
                            Preview::Scene(_, i, depth) => {
                                self.matrix.select(Value::SceneDepth(s, i));
                                let r = &self.controls.connections[connection(s, i)];
                                if r.bypass.value() {
                                    self.dirty.set(true);
                                    param::set_normalized_once(cx, r.bypass.as_ptr(), 0.);
                                }
                                if depth.is_some() || r.depth.value() == 0. {
                                    let depth = depth
                                        .unwrap_or_else(|| scene_drop(self.orbit_amounts()[i]));
                                    Value::SceneDepth(s, i).once(self, cx, 0.5 + depth * 0.5);
                                }
                            }
                        }
                        self.select_source(s);
                    } else if over == Some(Hit::Source(s)) {
                        if matches!(self.page, Page::Motion(_)) && x < 0. {
                            self.edit_source(s);
                        } else if self.selected == Some(s) {
                            self.selected = None;
                        } else {
                            self.select_source(s);
                        }
                    }
                }
                self.stop(cx);
            }
            WindowEvent::MouseUp(MouseButton::Right | MouseButton::Middle)
                if matches!(self.drag, Some(Drag::GalaxyCamera { .. })) =>
            {
                self.stop(cx);
            }
            WindowEvent::MouseDoubleClick(MouseButton::Left) => {
                self.stop(cx);
                if reset {
                    return true;
                }
                if let Some(Hit::Wheel(i)) = over {
                    self.play_wheel(i, if i == 0 { 0.5 } else { 0. });
                    return true;
                }
                if let Some(Hit::Cue(cue)) =
                    over.filter(|h| self.compact_orbit() && matches!(h, Hit::Cue(c) if *c >= FIRST))
                {
                    if let Some(scene) = &self.controls.bank.read().slots[cue - FIRST] {
                        cx.focus();
                        self.rename = Some(SceneRename::new(cue - FIRST, scene.name.clone()));
                        return true;
                    }
                }
                if let Some(hit) = over {
                    let is_fx_power = matches!(
                        hit,
                        Hit::Value(Value::Knob(i))
                            if matches!(
                                crate::effects::parameter(i),
                                Some((_, crate::effects::POWER))
                            )
                    );
                    if !is_fx_power && self.reset_parameter(cx, hit) {
                        return true;
                    }
                }
            }
            WindowEvent::MouseScroll(_, dy) if matches!(self.drag, Some(Drag::Route(_))) => {
                if let Some(Drag::Route(s)) = self.drag {
                    self.hover = Some((x, y));
                    let preview = self
                        .preview_target(s, over)
                        .map(|v| self.adjust_preview(v, dy * if fine { 0.002 } else { 0.02 }));
                    *self.monitor.preview.write() = preview;
                }
            }
            WindowEvent::MouseScroll(dx, dy) if self.drag.is_none() => {
                if self.orbit_expanded
                    && point_in_rect(x, y, self.orbit_panels.sky_bounds(self.browsing_galaxy()))
                    && self.source().is_none()
                    && self.controls.solo().is_none()
                    && matches!(
                        over,
                        Some(
                            Hit::GalaxySpace
                                | Hit::GalaxyPreset(_)
                                | Hit::OrbitPad
                                | Hit::AtlasGalaxy(_)
                                | Hit::Solo(_)
                        )
                    )
                {
                    if dy != 0. {
                        self.galaxy
                            .borrow_mut()
                            .camera
                            .zoom_by(dy * if fine { 0.35 } else { 1. });
                    }
                    return true;
                }
                if let Some(Hit::Offset(target, v)) = over {
                    let mut offsets = self.controls.edit_offsets();
                    let n = offsets.coeff(target, v);
                    offsets.set_row(target, v, n + dy * if fine { 0.005 } else { 0.05 });
                    drop(offsets);
                    self.bank_edited(cx);
                    return true;
                }
                if let (Some(Hit::Frame(_)), Page::Oscillators(osc @ 0..=2)) = (over, self.page) {
                    let count = self.frame_count(osc);
                    let step = if dy.abs() >= dx.abs() { -dy } else { dx };
                    if step != 0. {
                        self.assets.frame = (self.assets.frame % count)
                            .saturating_add_signed(step.signum() as isize)
                            .min(count - 1);
                    }
                    return true;
                }
                let Some(k) = self.key_for(over).or_else(|| {
                    if let Some(Hit::EqPoint(bus, i)) = over {
                        Some(Value::Knob(if i == eq::bell(bus) { i + 1 } else { i }))
                    } else {
                        None
                    }
                }) else {
                    return false;
                };
                if let Some(j) = voice_osc(k) {
                    let mut dial = VoiceDial::new(self, j, y);
                    if dy != 0. {
                        dial.step(self, cx, dy.signum());
                        dial.finish(self, cx);
                    }
                    return true;
                }
                let delta = if fine && matches!(k, Value::Knob(1 | 6 | 43)) {
                    1. / 4800.
                } else if fine {
                    0.001
                } else if matches!(k, Value::Knob(416 | 419 | 422 | 425 | 428 | 431)) {
                    1. / 24.
                } else if matches!(k, Value::Knob(1 | 6 | 43)) {
                    1. / 48.
                } else {
                    0.01
                };
                let before = k.value(self);
                let dir = if k == Value::Fade { -1. } else { 1. };
                let after = (before + dy * delta * dir).clamp(0., 1.);
                k.once(self, cx, after);
                if before != after
                    && (matches!(self.page, Page::OscMod(_) | Page::Noise(_))
                        || matches!(k, Value::Morph(_) | Value::SceneDepth(..)))
                {
                    self.recent_scroll = Some((k, std::time::Instant::now()));
                }
            }
            WindowEvent::FocusOut => {
                self.stop(cx);
                self.hover = None;
                self.confirm_clear = false;
            }
            WindowEvent::MouseLeave => {
                self.hover = None;
                *self.monitor.preview.write() = None;
            }
            WindowEvent::KeyDown(Code::Escape, _) => {
                if self.drag.is_some() {
                    self.stop(cx);
                } else if self.page.inputs() && self.input_pages.iter().any(Option::is_some) {
                    self.input_pages = [None; 2];
                } else if self.record_path {
                    self.record_path = false;
                    self.record_start = None;
                    self.record_samples.clear();
                } else if self.orbit_expanded {
                    if self.browsing_galaxy() && self.armed.is_some() {
                        self.disarm();
                    } else if self.orbit_panels.biospheres && self.controls.solo().is_some() {
                        self.orbit_panels.biospheres = false;
                    } else if self.controls.solo().is_some() {
                        self.controls.set_solo(None);
                    } else if self.selected.is_some() {
                        self.selected = None;
                    } else if self.orbit_panels.motion {
                        self.orbit_panels.motion = false;
                    } else if self.orbit_panels.presets {
                        self.orbit_panels.presets = false;
                    } else if self.orbit_panels.clear {
                        self.orbit_panels.clear = false;
                    } else if self.orbit_panels.atlas {
                        self.set_atlas_mode(false);
                    } else {
                        self.toggle_orbit();
                    }
                } else if self.page == Page::Effects
                    && self.rack_expanded()
                    && self.selected.is_none()
                {
                    self.set_rack_view(None);
                } else if self.selected.take().is_none() {
                    self.confirm_clear = false;
                    self.disarm();
                    self.controls.set_solo(None);
                }
            }
            _ => return false,
        }
        true
    }

    pub(super) fn tooltip(&self) -> String {
        if let Some(take) = &self.capture {
            return take.help().into();
        }
        if self.browser.tag_editor.is_some() {
            return self
                .browser
                .status
                .unwrap_or("Choose tags for this preset. Enter saves. Escape cancels.")
                .into();
        }
        let Some(hit) = self.hover.and_then(|(x, y)| self.raw_hit_at(x, y)) else {
            if self.page != Page::Library
                && self.inspector.open
                && self.menu.is_none()
                && self.response.is_none()
                && self
                    .hover
                    .is_some_and(|(x, y)| point_in_rect(x, y, inspector::PARAM))
            {
                if let ControlState::Blocked(reason) | ControlState::Quiet(reason) =
                    self.state(Hit::Value(self.inspector.target))
                {
                    return reason.into();
                }
            }
            return self.control_help();
        };
        let state = self.state(hit);
        if let ControlState::Blocked(reason) = state {
            return reason.into();
        }
        if hit == Hit::OrbitButton(0) || (self.record_path && hit == Hit::OrbitPad) {
            if self.record_path && hit == Hit::OrbitButton(0) {
                return "Cancel Rec Arm without drawing a new path.".into();
            }
            if self.record_path {
                return "Rec armed — click and drag to record an Orbit loop with exact timing. Click Rec or press Escape to cancel.".into();
            }
            return "Arm Orbit recording. Click and drag on Orbit to record a loop with exact speed and timing.".into();
        }
        if let Some(i) = destination(Some(hit)) {
            let pad = core_axis_filter(i);
            let corner = (0..FILTERS).find(|&j| core_corners(j).contains(&i));
            if pad.or(corner).is_some() {
                if pad.is_some() {
                    return "Drag toward a corner to hear more of that filter sound. The center blends all four equally.".into();
                } else {
                    let n = crate::studio::pick(self.sound().knobs[i], crate::studio::CORES.len());
                    return format!("{} Click to change this corner.", choices::filter_description(n));
                }
            }
        }
        let mut text = self.control_help();
        if self.drag.is_none()
            && (self.key_for(Some(hit)).is_some()
                || matches!(
                    hit,
                    Hit::Speed(_)
                        | Hit::Offset(..)
                        | Hit::EqPoint(..)
                        | Hit::EnvPoint(..)
                        | Hit::Filter(_)
                        | Hit::GestureBar(_)
                        | Hit::OrbitPad
                ))
        {
            text.push_str(if cfg!(target_os = "macos") {
                " Double-click or Cmd-click to reset."
            } else {
                " Double-click or Ctrl-click to reset."
            });
        }
        if self.drag.is_none()
            && !self.orbit_expanded
            && !matches!(hit, Hit::Cue(_) | Hit::Silence(_) | Hit::Delete(_))
            && (inspector::parameter(hit).is_some() || inspector::has_readout(hit))
        {
            text.push_str(if cfg!(target_os = "macos") {
                " Tap Option to inspect."
            } else {
                " Tap Alt to inspect."
            });
        }
        if let ControlState::Quiet(reason) = state {
            return format!("{text}  {reason}");
        }
        text
    }
    fn control_help(&self) -> String {
        if self.response.is_some() {
            return "Drag across the graph to draw a response. Each stroke is one undo step. Done or Escape closes the editor.".into();
        }
        if let Some(menu) = &self.menu {
            if let Some(text) = menu.filter_help(self.hover) {
                return text;
            }
            return "Choose an option or use the arrow keys and Enter. Escape cancels.".into();
        }
        if self.assets.mode != TableTool::Wave && matches!(self.hovered(), Some(Hit::Pencil)) {
            if let (Page::Oscillators(osc), Some((x, y))) = (self.page, self.hover) {
                let (h, _) = self.assets.coordinate(x, y);
                let describe = |s: &crate::spectrum::Spectrum| {
                    format!("Harmonic {h}    {:.2}%    {:+.1}°     Drag to draw {}. Escape cancels the stroke.",100.*s.value(h,false).powi(2),180.*s.value(h,true),if self.assets.mode==TableTool::Phase{"phase"}else{"levels"})
                };
                if let Some(s) = &self.assets.spectrum {
                    return describe(s);
                }
                return describe(&crate::spectrum::Spectrum::read({
                    let table = self.table_drawing(osc);
                    &table.cycles[self.assets.frame % table.cycles.len()].clone()
                }));
            }
        }
        if matches!(self.drag, Some(Drag::Insert { .. })) {
            return "Release on a row to move this effect. Escape or release outside the rack to cancel.".into();
        }
        if self.browser.naming.is_some() {
            if self.browser.creating_bank {
                return "Name the new galaxy and press Enter to create its folder. Escape cancels."
                    .into();
            }
            return "Type a preset name and press Enter to save in the selected user galaxy. Escape cancels.".into();
        }
        if self.browser.searching {
            return "Type to filter presets by name, galaxy or tag. Enter or Escape closes search."
                .into();
        }
        if let Some((_, text)) = &self.expression {
            if let Err(msg) = crate::formula::Formula::compile(text) {
                return format!("{msg}  ·  Esc cancels");
            }
            return "t phase · d drawing · x/y macros · v velocity · p pressure · sin(t), tri(t), wrap(t) · Enter applies · Esc cancels".into();
        }
        if self.rename.is_some() {
            return "Type a scene name. Enter saves it and Escape cancels.".into();
        }
        if let Some(Drag::Route(s)) = self.drag {
            if matches!(self.hovered(), Some(Hit::Via(_))) {
                return format!("Drop {} to scale this routing depth.", SOURCES[s]);
            }
            if let Some(preview) = self.preview() {
                let (name, depth) = match preview {
                    Preview::Sound(_, i, n) => (
                        self.destination_name(i).to_owned(),
                        n.unwrap_or_else(|| self.sound().preview_depth(s, i)),
                    ),
                    Preview::Scene(_, i, _) => {
                        (format!("Gravity {}", SLOTS[i]), self.route(s, i).depth)
                    }
                };
                return format!("{} → {name}    {:+.1}%    Scroll to adjust depth. Shift for fine changes. Drop to apply or move away to cancel.", SOURCES[s],depth*100.);
            }
            return format!(
                "Drag {} onto a control. Hover over the cog to reach Glide. Scroll to adjust depth before dropping.",
                SOURCES[s]
            );
        }
        let h = match self.drag {
            Some(Drag::Offset { target, voice, .. }) => Some(Hit::Offset(target, voice)),
            _ => self.hovered(),
        };
        if self.group_menu {
            if let Some(Hit::MatrixGroup(group)) = h {
                let (first, label) = GROUPS[group];
                let end = GROUPS.get(group + 1).map_or(MATRIX_KEYS.len(), |g| g.0);
                return format!(
                    "{label}   ·   {} through {}",
                    self.destination_name(MATRIX_KEYS[first]),
                    self.destination_name(MATRIX_KEYS[end - 1])
                );
            }
            return "Select a destination group. Escape closes the list.".into();
        }
        if let Some(Hit::Cue(c)) = h.filter(|_| self.compact_orbit()) {
            if c >= FIRST {
                if let Some(scene) = &self.controls.bank.read().slots[c - FIRST] {
                    if self.armed.is_some() || self.controls.solo().is_some() {
                        return format!("{}   ·   Click to cue. Double-click to rename.", scene.name);
                    }
                    if self.selected.is_none() {
                        return format!("{}   ·   Click to cue, drag to blend or double-click to rename. Drop a source on this row or its planet.", scene.name);
                    }
                }
            }
        }
        if let Some(Hit::Source(s)) = h.filter(|_| self.drag.is_none()) {
            let count = self.sound().depth[s]
                .iter()
                .enumerate()
                .filter(|(i, v)| !retired(*i) && v.abs() > 1e-5)
                .count()
                + (0..SLOTS.len())
                    .filter(|&i| self.route(s, i).depth != 0.)
                    .count();
            let label = if count == 1 { "route" } else { "routes" };
            let hint = if s == PITCH_WHEEL {
                "Drag to a control or scene. Bend down for negative modulation or up for positive. Centre adds zero."
            } else if s == CHORD_SIZE {
                "The number counts pitches. The meter tracks combined amplitude, full at 8 notes. Use size in formulas."
            } else if s == CHORD_SPAN {
                "The number shows semitones. The meter tracks envelope-weighted spread, full at 4 octaves. Use span in formulas."
            } else if s == GAIN_REDUCTION {
                "Main compressor attenuation before makeup and Mix. Full at 24 dB. Use gr in formulas."
            } else if s == GLIDE_VELOCITY {
                "Glide speed is positive going up, negative going down and zero at rest. Drag to a control or scene."
            } else if s == ORBIT_SPEED {
                "Normalized Orbit travel speed per voice. Zero at rest, rises on fast paths. Use ospd in formulas."
            } else if s == ORBIT_ACCEL {
                "Orbit velocity change magnitude per voice. Spikes on starts, stops and sharp turns. Use oacc in formulas."
            } else if s == ORBIT_DIR_X {
                "Horizontal unit direction of Orbit motion (-1 left, +1 right, 0 at rest). Use odx in formulas."
            } else if s == ORBIT_DIR_Y {
                "Vertical unit direction of Orbit motion (-1 up, +1 down, 0 at rest). Use ody in formulas."
            } else if s == ORBIT_CURVATURE {
                "Path turning curvature per voice. Low on straight segments, high on tight bends. Use ocrv in formulas."
            } else if s == ORBIT_PROXIMITY {
                "Gravity proximity to the nearest enabled scene planet. Full on a planet. Use oprx in formulas."
            } else if matches!(self.page, Page::Motion(_))
                && self.hover.is_some_and(|(x, _)| x < 0.)
            {
                "Click to edit this modulator. Drag to assign it or press Tab to edit depths."
            } else if matches!(s, 7 | 8) {
                "Drag the label to route. Set the rate below."
            } else {
                "Drag to a control or scene. Click or press Tab to edit depths."
            };
            return format!("{}   ·   {count} {label}   ·   {hint}", SOURCES[s]);
        }
        let target = match self.drag {
            Some(Drag::Voices(dial)) => Some(Value::Knob(stack(dial.osc))),
            Some(Drag::Pad(pad)) => Some(Value::Knob(pad.keys[0])),
            Some(Drag::Adjust { key, .. } | Drag::Field(key, _) | Drag::Position(key, ..)) => {
                Some(key)
            }
            _ => self.key_for(h),
        };
        if let Some(Value::Macro(i)) = target {
            if i >= 2 {
                let g = self.controls.design.read().generators[i - 2];
                if g.mode != 0 {
                    let speed =
                        availability::macro_rate(g.sync, self.controls.macros[i].amount.value());
                    return format!("Macro {}  ·  {speed}    Drag the knob to change generator speed. Drag the name to assign its output.",i+1);
                }
            }
            return format!("Macro {}   ·   {:.1}%   ·   Drag the knob to set its value. Drag its name to assign it.",i+1,self.controls.macros[i].amount.value()*100.);
        }
        if let Some(Value::SceneDepth(s, i)) = target {
            let r = self.route(s, i);
            let depth = inspector::dragged_depth(self, Value::SceneDepth(s, i)).unwrap_or(r.depth);
            return format!("{} to Gravity {}    {:+.1}%    {}    {}    Drag for depth. Right-click removes the route. Tab toggles depth editing.",
                SOURCES[s],SLOTS[i],depth*100.,if r.per_note {"Per note"} else {"Global"},if r.bipolar {"Bipolar"} else {"Unipolar"});
        }
        if let Some(Value::Depth(s, i)) = target {
            let depth = inspector::dragged_depth(self, Value::Depth(s, i))
                .unwrap_or_else(|| self.sound().depth[s][i])
                * 100.;
            return format!("{} to {}   {depth:+.1}%     Drag right or up to increase depth. Hold Shift for fine changes. Right-click to remove.",SOURCES[s],self.destination_name(i));
        }
        if let Some(Value::Knob(i)) = target {
            if voice_osc(Value::Knob(i)).is_some() {
                return if self.controls.design.read().eco {
                    "Voices    Drag or scroll to set 1–4 voices in Eco. Additional lanes stay saved until you turn Eco off."
                } else {
                    "Voices    Drag or scroll to set 1–16 voices. Larger stacks use more CPU."
                }.into();
            }
            if let Some(pad) = pads::Pad::find(self.page, self.engines(), self.view_state(), i) {
                let sound = self.sound();
                let [a, b] = pad.keys.map(|key| sound.knobs[key]);
                if i == BLEND_X {
                    let [g1, g2, g3] = crate::filters::Chain::new(&sound.knobs).output_gains();
                    return format!("Drag toward a filter to hear more of it. Center gives equal weight. After sends, F1 {:.0}%   F2 {:.0}%   F3 {:.0}%.",100.*g1,100.*g2,100.*g3);
                }
                if WAVE_X.contains(&i) {
                    return format!("X {:.0}%   Y {:.0}%    Drag to mix the four waveforms. Drop a source on X or Y.", 100. * a, 100. * b);
                }
                if FILTER_KEYS.iter().any(|&cut| i == cut + 2) {
                    let [lp, bp, hp] = crate::waves::shape_weights(a, b);
                    return format!("Drag toward LP to keep lows, BP for the middle, or HP to keep highs.   LP {:.0}%   BP {:.0}%   HP {:.0}%", lp * 100., bp * 100., hp * 100.);
                }
                if core_axis_filter(i).is_some() {
                    return format!("X {:.0}%   Y {:.0}%    Drag to blend the four cores. Drop a source on X or Y.",100.*a,100.*b);
                }
                let [a, b, c] = crate::waves::shape_weights(a, b);
                return format!("Soft {:.1}%   Clip {:.1}%   Fold {:.1}%    Drag to blend. Drop a source on X or Y.",a*100.,b*100.,c*100.);
            }
            if i == 200 && self.free_orbit() {
                return "Orbit speed in Hz. Drag horizontally for continuous playback speed, independent of host tempo.".into();
            }
            if let Some(j) = OSC_TRACK.iter().position(|&key| key == i) {
                if self.controls.library.read().engines[j].native_c4() {
                    return "Drag to set tracking. The piano previews the range around C3 plus Pitch. At 0%, playback stays at the C4 rate plus Pitch.".into();
                }
                return "Drag to set tracking. The piano previews the range around C3 plus Pitch. At 0%, the oscillator holds A4 plus Pitch.".into();
            }
            if let Some(j) = POSITIONS.iter().position(|&p| p == i) {
                match self.controls.library.read().engines[j] {
                    Kind::Basic=>return "Pulse width. Sweep the high portion of the cycle from 10% to 90%.".into(),
                    Kind::Noise=>return "Color tilt. Tilt the noise spectrum warmer on the left or brighter on the right.".into(),
                    _=>()
                }
            }
            if (SHAPE..SHAPE + 9).contains(&i) {
                let uses = availability::curve_users(&self.sound().knobs);
                return format!("Draw output level against input level. Shift-drag one point. Enable Waveshaper and raise Mix to hear it in the stereo rack. {uses}");
            }
            if i == AMP_LINK {
                let amount = self.sound().knobs[AMP_LINK] * 100.;
                return format!("Amp envelope link · {amount:.0}%. Click to switch shapes, drag to blend, or drop Mod wheel here to sweep between them.");
            }
            if (LINK_ADSR..N).contains(&i) {
                return format!("{} · {}. Edits the shared envelope. Lower Link to edit individual shapes.", NAMES[i], readout(i, self.sound().knobs[i]));
            }
            if let Some(row) = env_index(i) {
                let source = amp_label(row, self.controls.design.read().amp_routing.targets[row]);
                let value = crate::patch::readout(i, self.sound().knobs[i]);
                let stage = ["attack", "decay", "sustain", "release"][i - ADSR[row]];
                return format!("{source} {stage} · {value}. At 100% Link, all four use the shared shape.");
            }
            if i == MATRIX_MIX {
                return "Scale all 48 Phase, FM and Ring amounts together. Sync and Fold stay independent.".into();
            }
            if let Some((group, to, from)) = matrix_address(i) {
                let name = ["Osc A", "Osc B", "Osc C", "Noise"];
                let action = match (group, to) {
                    (0, 3) => "shifts the read position of",
                    (1, 3) => "modulates the playback speed of",
                    (0, _) => "shifts the phase of",
                    (1, _) => "modulates the frequency of",
                    _ => "multiplies the signal of",
                };
                return format!(
                    "{} {action} {}. Matrix mix scales this amount.",
                    name[from], name[to]
                );
            }
            if i == CHAIN_ORDER {
                return "Choose which filter comes first, second and last. Raise a send below to pass sound from one to the next.".into();
            }
            if matches!(i, SERIES | PATHS) {
                let chain = crate::filters::Chain::new(&self.monitor.frame.read().values);
                let j = usize::from(i == PATHS);
                let sent = (chain.links[j] * 100.).round() as i32;
                return format!("Filter {} sends {sent}% to Filter {}. The other {}% goes to Output mix. At 100% all of it goes through the next filter.",
                    chain.order[j] + 1, chain.order[j + 1] + 1, 100 - sent);
            }
            if i == PATHS + 1 {
                let [a, b, c] = crate::filters::Chain::new(&self.monitor.frame.read().values).order;
                return format!("Spread the inputs apart. Filter {} moves left and Filter {} moves right. Filter {} stays unchanged.", a + 1, c + 1, b + 1);
            }
            if (175..=177).contains(&i) {
                return "Choose the oscillator that resets this row’s phase when Sync is raised."
                    .into();
            }
            if (170..=173).contains(&i) {
                let k = self.sound().knobs;
                let bypass = self.controls.view_design().bypass.filters;
                let paths = (0..FILTERS)
                    .filter(|&j| !bypass[j] && availability::feedback(&k, j))
                    .map(|j| ["F1", "F2", "F3"][j])
                    .collect::<Vec<_>>();
                let status = if paths.is_empty() {
                    String::new()
                } else {
                    format!(" Used by {}.", paths.join(", "))
                };
                let help = match i {
                    170 => "At 0% each filter repeats its own sound. At 100% it repeats the previous filter. The last feeds the first.",
                    171 => "Add grit to each repeat. Higher settings make the repeats distort more.",
                    172 => "Choose how Drive colors the repeats. Soft rounds the peaks. Hard cuts them off.",
                    _ => "Remove bass from the repeats to keep low notes from building up.",
                };
                return format!("{help}{status}");
            }
            if matches!(i, 157 | 164 | 351) {
                return "Choose the input drive. Overload accents bass between two saturating stages. Slew rounds fast, loud transitions.".into();
            }
            if let Some((crate::effects::CHORUS, column @ 0..=4)) = crate::effects::parameter(i) {
                let mode = self.controls.view_design().chorus_mode;
                return if mode == crate::effects::ChorusMode::Modern {
                    match column {
                        0 => "Set the chorus LFO speed in Hz.",
                        1 => "Set the pitch-modulation depth of the dual delay taps.",
                        2 => "Set the base delay time before modulation.",
                        3 => "Offset the left and right LFO phase for stereo width.",
                        _ => "Feed the delayed taps back into the chorus input.",
                    }
                } else {
                    match column {
                        0 => "Scale the analog BBD sweep speed. Centre restores the classic rate.",
                        1 => "Scale the analog BBD delay excursion. At zero the delay stays fixed.",
                        2 => "Set the warm BBD low-pass tone cutoff on the wet chorus returns.",
                        3 => "Set the wet stereo width. At zero the two delay returns sum to mono.",
                        _ => "Add subtle filtered BBD clock hiss to the wet returns, gated when silent.",
                    }
                }
                .into();
            }
            if let Some((bus, column)) = eq_parameter(i) {
                let scope = match bus {
                    EqBus::PreFx => "Pre-FX bus EQ before the effects rack.",
                    EqBus::PostFx => "Post-FX bus EQ after the effects rack.",
                    EqBus::DelayPre => "Pre-filter EQ on Delay’s wet input only (dry signal stays untouched).",
                    EqBus::ReverbPre => "Pre-filter EQ on Reverb’s wet tank input only (dry signal stays untouched).",
                };
                let detail = match column {
                    0 => "Adjust the low shelf at 140 Hz.",
                    1 => "Set the bell centre frequency from 60 Hz to 12 kHz.",
                    2 => "Boost or cut the bell band. Drag the bell handle in the graph for frequency and gain together.",
                    3 => "Adjust bell bandwidth (Q). Scroll over the bell handle to change Q directly.",
                    4 => "Adjust the high shelf at 5.7 kHz.",
                    5 => "Blend the EQ with its dry bus signal.",
                    _ => "Toggle this EQ stage on or off.",
                };
                return format!("{}    {detail} {scope}", self.destination_name(i));
            }
            if let Some((crate::effects::STEREOIZER, column @ 0..=4)) = crate::effects::parameter(i) {
                return match column {
                    0 => "Set the Haas decorrelation delay in milliseconds. Added side energy cancels cleanly in mono.",
                    1 => "High-pass the decorrelated side signal so low frequencies stay centered.",
                    2 => "Set how much delayed decorrelated energy is injected into the side channel.",
                    3 => "Scale Mid/Side stereo width. Centre keeps 100%; fully left folds to mono.",
                    _ => "Roll off high frequencies on the decorrelated side signal to soften comb brightness.",
                }.into();
            }
            if let Some((crate::effects::PAD_HALO, column @ 0..=4)) = crate::effects::parameter(i) {
                return match column {
                    0 => "Broaden harmonic phase diffusion on the bus and micro-detune spread across voice oscillators.",
                    1 => "Spread diffuser spacing and oscillator detune width for lush PadSynth-like shimmer.",
                    2 => "Increase allpass phase diffusion density and per-voice L/R phase decorrelation.",
                    3 => "Tilt the diffused halo warmer (left) or airier (right) without changing dry balance.",
                    _ => "Widen stereo phase independence across both the bus diffuser and voice unison spread.",
                }.into();
            }
            if let Some((crate::effects::VINTAGE, column @ 0..=4)) = crate::effects::parameter(i) {
                return match column {
                    0 => "Add slow per-voice thermal pitch drift and subtle bus wow motion.",
                    1 => "Introduce per-voice analog component variance across pitch, filter cutoff, resonance and decay.",
                    2 => "Add console and tape harmonic warmth with gentle asymmetric saturation.",
                    3 => "Increase tape flutter modulation and per-voice oscillator phase looseness.",
                    _ => "Soften high-frequency air and widen per-voice envelope decay tolerance.",
                }.into();
            }
            if let Some((crate::effects::SYMPATHY, column @ 0..=4)) = crate::effects::parameter(i) {
                return match column {
                    0 => "Couple summed voice energy back into active voices’ resonators, weighted by held-chord consonance.",
                    1 => "Pull the soundboard resonance toward harmonic ratios for richer overtone bloom.",
                    2 => "Damp high frequencies in the sympathetic soundboard and bridge network.",
                    3 => "Extend soundboard feedback sustain and sympathetic resonator coupling depth.",
                    _ => "Spread the sympathetic soundboard image across stereo.",
                }.into();
            }
            if let Some((crate::effects::SUSTAINER, column @ 0..=4)) = crate::effects::parameter(i) {
                return match column {
                    0 => "Drive AGC feedback into oscillator drive, filter drive and bus sustain without runaway.",
                    1 => "Emphasize singing upper overtones and cross-oscillator FM bloom.",
                    2 => "Control how smoothly and deeply feedback blooms into resonator bow pressure and sustain.",
                    3 => "Set the AGC tracking threshold that regulates sustained feedback headroom.",
                    _ => "Shape the brightness of the sustained harmonic feedback path.",
                }.into();
            }
            if crate::studio::choices(i).is_some() {
                return format!(
                    "{}    Choose a value or drop a source to modulate it.",
                    self.destination_name(i)
                );
            }
            let help = match i {
                IN_MAIN_GAIN | IN_AUX_GAIN => "Set the bus level before analysis, capture and processing. Fully left mutes this input.",
                IN_MAIN_WIDTH | IN_AUX_WIDTH => "Set stereo width before analysis and capture. Centre preserves the original image.",
                IN_THRU_LEVEL => "Send Main directly to Effects without a voice. Zero silences just this path.",
                IN_GATE_THRESH => "Start a voice when the selected input crosses this level.",
                AUX => "Set the level sent to the filters. Osc Modulation uses the signal before Level. Choose the source in Noise.",
                BODY_EXT_EXCITE => "Blend the external exciter into Resonance. Choose an input and raise the Resonance mix to hear it.",
                AUDIO_EXT_MAIN | AUDIO_EXT_AUX => "Use this bus’s audio waveform on supported modulation routes. Zero restores feature modulation.",
                SHAPE..=288 => "Draw across the curve. Shift-drag a single knot for fine control. Drop a source on a knot to modulate it.",
                178..=180 => "Fold the oscillator before the filter sends. Drag right or up for more folding.",
                _ if engine_control(i).is_some_and(|(j, n)| n == 4 && self.engines()[j] == Kind::LiveCloud) =>
                    "Lookback places grains behind the live input. The shaded window shows Size and Scatter. Available history limits the age while the buffer fills.",
                _ if engine_control(i).is_some_and(|(j, n)| n == 12 && self.engines()[j] == Kind::LiveCloud) =>
                    "Below 50% slows read drift. At 50% and above, latches a snapshot so grains keep playing while input records.",
                _ if engine_control(i).is_some_and(|(j, n)| n == 13 && self.engines()[j] == Kind::LiveCloud) =>
                    "Transpose the live grains independently of the oscillator pitch.",
                _ if engine_control(i).is_some()=>crate::studio::help(i),
                268 | 270 => "Drag to widen the crossfade around the split. Shift-drag vertically for fine changes.",
                POS_A | POS_B | POS_C if matches!(self.page,Page::Oscillators(_)) => "Drag the slider to set the oscillator’s position. Shift-drag for fine control. Drop a modulator here to vary the sounding frame.",
                POS_A | POS_B | POS_C => {
                    "Scan the wavetable by dragging across the waveform or changing Position."
                }
                1 | 6 |43 => "Drag or scroll to tune in semitones. Hold Shift to adjust in cents.",
                3 | 8 |45|272 => "Point left or right to position the sound. The middle snaps to centre. Shift-drag vertically for fine changes.",
                216|372|397|278=>"Pull the circles apart for more stereo width. Drag toward the centre to narrow the field.",
                4 | 9 |46 => "Set the level after the oscillator shaper and before the mix shaper.",
                50|55|60=>"Offset stacked pitches symmetrically by up to 50 cents.",
                51|56|61=>"Pull the circles apart to spread the unison voices. Use two or more voices to hear the difference.",
                52|57|62=>"Stretch the upper harmonics while keeping the fundamental in tune.",
                53|58|63=>"Bend the oscillator phase to reshape each cycle.",
                SEND..=89 | SEND3..CHAIN_ORDER => "Drag horizontally to send this source to the filter. Turn all three sends down to silence the source.",
                MODE | MODE2 | MODE3 => "Drag the LP / BP / HP triangle to blend low-pass, band-pass and high-pass responses.",
                TRACK | 74 | TRACK3 => "Higher notes move the cutoff up. At 100% it follows the notes you play, starting from middle C.",
                CUTOFF | RES | CUT2 | RES2 | CUT3 | RES3 => "Drag the graph handle for cutoff and resonance together, or drag a modulator onto the graph.",
                WET | 78 | WET3 => "At 0% you hear the input. At 100% you hear the filtered sound.",
                156 | 163 | 350 => "Raise Drive to add grit. Pre shapes sound before the filter. Post shapes it afterward.",
                158 | 165 | 352 => "Send some sound back through this filter. Raise it for stronger ringing or repeats.",
                159 | 166 | 353 => "Soften the high frequencies each time the sound repeats.",
                160 | 167 | 354 => "Increase the time between repeats. This also changes the pitch of a comb filter.",
                MIX => "Drive the oscillator mix going into each filter. Zero bypasses the stage.",
                DRIVE_A | DRIVE_B | DRIVE_C => "Drag the knob to change oscillator output drive. Blend Soft, Clip and Fold on the triangle. Zero bypasses this stage.",
                FX..GLIDE | FX_EXT..FX_END if matches!(crate::effects::parameter(i), Some((_, crate::effects::POWER)))=>"Click to toggle this effect. Power can also be morphed or modulated without changing Mix.",
                FX..GLIDE | FX_EXT..FX_END if matches!(crate::effects::parameter(i), Some((_, 5)))=>"Drag horizontally to blend this effect with its input. Power and Mix are both stored in scenes.",
                FX_EXT..FX_END =>"Drag horizontally to adjust. Shift for fine changes. The newest voice drives modulation of this stereo effect.",
                TONE.. =>crate::studio::help(i), AUDIO.. =>"Run this waveform at 20–5120 Hz independently of tempo on supported oscillator and filter routes. Off uses the regular LFO rate.",
                SYNC_DEPTH.. => "Blend toward hard sync. The selected source restarts this oscillator on each cycle.",
                GLIDE=>"Set glide between overlapping notes, up to two seconds per interval in Time or per octave in Rate. Drag horizontally or drop a source here.",
                111=>"Set delay time from 10 ms to two seconds. Changes bend the pitch of the echoes.",
                113=>"Feed repeats across the stereo field. At 100% each repeat switches sides.",
                119=>"Adjust the time for the reverb to decay by 60 dB.",
                FX.. =>"Drag horizontally to adjust. Shift for fine changes. The newest voice drives modulation of this stereo effect.",
                ATTACK => "Set the time from a note strike to peak level.",
                DECAY => "Set how quickly the envelope falls from its peak to the sustain level.",
                SUSTAIN => "Set the level held until the key or sustain pedal is released.",
                RELEASE => "Set how long the sound lingers after release.",
                RATE_1 | RATE_2 => "Set the free LFO speed in Hz. Tempo divisions override this rate.",
                40|41=>"Set the rate of new random values. Hold jumps between them and Smooth interpolates.",
                18 | 20 => "Morph from sine through triangle and saw to pulse in Classic mode. Custom mode uses the drawn curve.",
                OUT => {
                    "Drag or scroll to adjust output gain before the stereo safety limiter."
                }
                _ if i % 2 == 1 => "Drive this shaper harder. Zero bypasses the stage.",
                _ => "Blend between soft saturation, hard clipping and wavefolding.",
            };
            if matches!(self.page, Page::Filters)
                && (FILTER_TRACKS.contains(&i)
                    || FILTER_MIX.contains(&i)
                    || matches!(i, MODE | MODE2 | MODE3)
                    || FILTER_TONES.iter().any(|&t| (t + 1..=t + 6).contains(&i)))
            {
                return format!(
                    "{}    Drag horizontally or vertically. {help}",
                    self.destination_name(i)
                );
            }
            return format!("{}    {help}", self.destination_name(i));
        }
        match h {
            Some(Hit::Cue(LIVE)) => "Return to your working sound and reset scene gravity.",
            Some(Hit::Cue(_)) if !self.compact_orbit() => "Click the name to cue this scene. Drag or scroll the name to blend.",
            Some(Hit::Cue(_)) => "Click to cue this scene. Double-click to rename.",
            Some(Hit::Solo(_)) if !self.compact_orbit() && self.controls.solo().is_some() => "Click another planet to switch solo. Click the foreground planet or empty space to return to the blend.",
            Some(Hit::Solo(_)) if !self.compact_orbit() => "Click to solo this scene. Shift-drag to move it. Right-click to toggle its influence on the blend.",
            Some(Hit::Solo(i)) if self.controls.solo()==Some(i)=>"Exit Solo and restore the cue and all scene movement. Your scene edits stay saved.",
            Some(Hit::Solo(_))=>"Edit this scene directly with incoming gravity routes paused. Sound modulation keeps playing. Undo reverses edits.",
            Some(Hit::Cancel) if !self.compact_orbit() => "Exit solo and restore the previous blend.",
            Some(Hit::Cancel) if self.controls.solo().is_some() && self.armed.is_none()=>"Return to the previous mix. Solo edits are already saved to the scene.",
            Some(Hit::Cancel) => "Disarm without writing the scene. Keep the current sound.",
            Some(Hit::Clear) => "Click twice to erase this slot and return to Live.",
            Some(Hit::Arm(i)) if self.armed == Some(i) => "Save the current sound, depths, WAVs, tables, curves, voice offsets and effect order here. Oscillator engines stay shared.",
            Some(Hit::Arm(_)) => "Arm this slot, then press Save to store the current sound. Cancel keeps your edits.",
            Some(Hit::Value(Value::Morph(_))) if self.controls.solo().is_some()=>"Gravity paused in Solo. Exit Solo to hear all scene routes.",
            Some(Hit::Value(Value::Morph(_))) => "Drag to scale this planet's gravity pull and blend weight. Drop a source here to modulate it.",
            Some(Hit::Value(Value::Fade)) => "Jump Speed controls cue and Orbit transitions from four seconds to instant. It stays with the project when you load a preset.",
            Some(Hit::GroupMenu)=>"Choose a group of sound destinations.",
            Some(Hit::EnvPoint(_,node))=>["Drag the peak left or right to set attack time.","Drag horizontally for decay and vertically for sustain.","Drag left for a longer release, right for a shorter one."][node],
            Some(Hit::Filter(_)) => "Drag left or right to choose the cutoff frequency. Drag up to emphasize notes near it.",
            Some(Hit::Wheel(0)) => "Pitch bend · Drag up or down by two semitones. Release to centre. Drag the Pitch label to assign a bipolar route.",
            Some(Hit::Wheel(_)) => "Mod wheel · Drag vertically for CC1. Double-click to reset. Drag the Mod label to assign a route.",
            Some(Hit::Piano) => pleasant_ui::playable_keyboard::HELP,
            Some(Hit::InspectorTiming)=>"Switch between route depth and smoothing or quantization.",
            Some(Hit::Rail(true))=>"Show Parameter Inspector for the last control. Drag a source over this tab to assign it here.",
            Some(Hit::Rail(false))=>"Show the modulators. Drag a source to a control or scene, or press Tab to edit depths.",
            Some(Hit::Pin)=>"Pin this parameter while you move across other controls. Click again to follow the pointer.",
            Some(Hit::InspectAxis(_))=>"Inspect this pad axis and its incoming routes. Drop a source here to connect it.",
            Some(Hit::InspectScene(_))=>"Inspect the modulation feeding this scene without recalling it.",
            Some(Hit::Eco) if self.controls.design.read().eco => "Eco on    Limited to 4 voices per unison stack, 4 overlapping grains and 12 Resonance modes. Click to hear the saved values.",
            Some(Hit::Eco) => "Eco off    Click to limit each unison stack to 4 voices, grain overlap to 4 and Resonance to 12 modes.",
            Some(Hit::ShapePreset(_)) => "Replace the nine shared curve points. Enable Waveshaper to process the stereo mix. Drawn filters and Curve macros also use these points.",
            Some(Hit::PreEqToggle(bus)) if self.pre_eq_expanded() == Some(bus) => "Collapse this Pre EQ editor and return to the effects rack. Escape also closes it.",
            Some(Hit::PreEqToggle(EqBus::DelayPre)) => "Open the Delay wet-input Pre EQ editor. Shapes only the signal entering the delay line; dry signal stays untouched.",
            Some(Hit::PreEqToggle(_)) => "Open the Reverb wet-input Pre EQ editor. Shapes only the signal entering the reverb tank; dry signal stays untouched.",
            Some(Hit::ChorusMode) => "Switch Chorus engine between Modern dual-tap sine and Analog I / II / Dual BBD modes.",
            Some(Hit::FilterLoopToggle) if self.filter_loop_visible(&self.sound()) => "Hide the shared feedback controls. The sound stays the same.",
            Some(Hit::FilterLoopToggle) => "Show how the three filters share and color their repeats. Raise Return on a filter to hear them.",
            Some(Hit::FlowEqFocus(EqBus::PreFx)) => "Bus-level Pre-FX EQ running immediately before the stereo Effects rack.",
            Some(Hit::FlowEqFocus(_)) => "Bus-level Post-FX EQ running immediately after the stereo Effects rack before Out.",
            Some(Hit::VocToggle) if self.rack_detail == Some(RackDetail::Vocoder) => "Collapse the Vocoder and return to the rack. Escape also closes the graph.",
            Some(Hit::VocToggle) => "Expand the 24-band stereo Vocoder spectrum and routing view.",
            Some(Hit::OscInputBus(_))=>"Choose the Main or Aux input for this oscillator and its capture buffer.",
            Some(Hit::EnvTarget(..))=>"Toggle a source for this envelope. Select as many as you like. A source without an envelope plays steadily while the note is held.",
            Some(Hit::EnvOp(_))=>"Add sums envelopes on the same source. Multiply scales that sum, or multiplies the envelopes together when all use Multiply.",
            Some(Hit::Retrigger(_))=>"Overlapping notes in Mono and Legato. Follow uses the voice mode. Always restarts this envelope. Hold keeps it running.",
            Some(Hit::CaptureLive(_))=>"Take up to two seconds from this input. Choose an oscillator and Sample or Table before switching engines.",
            Some(Hit::InputAction(a)) => a.help(),
            Some(Hit::Inputs) if self.page.inputs() => "Return to your previous editor.",
            Some(Hit::Inputs) => "Open both input buses, check their levels, choose a voice trigger or send Main straight to Effects.",
            Some(Hit::Back) => "Return to the previous editor without changing the sound.",
            Some(Hit::InputDestinations(b)) if self.input_pages[b].is_some() => "Close destinations to edit the modulation source and audio rate.",
            Some(Hit::InputDestinations(_)) => "Show destinations. Solid lines mark audio paths and dashed lines mark modulation. Click a destination to open it.",
            Some(Hit::InputLinks(_, true)) => "Show the next destinations for this input.",
            Some(Hit::InputLinks(_, false)) => "Show the previous destinations for this input.",
            Some(Hit::RackToggle(u)) => {
                let p = self.sound();
                let design = self.controls.view_design();
                if self.rack_unit_can_expand(&p, &design, u) {
                    return format!("Expand or collapse {} controls.", crate::effects::TITLES[u]);
                }
                return format!(
                    "{} is bypassed. Enable power or modulate a parameter to expand it.",
                    crate::effects::TITLES[u]
                );
            }
            Some(Hit::RackSlot(slot))=> {
                let unit = self.controls.view_design().order.ids()[slot];
                return format!("Open {} in the rack.",crate::effects::TITLES[unit])
            },
            Some(Hit::Page(Page::Noise(_)))=>"Choose noise or an audio input. Level controls the filter feed. Osc Modulation uses the signal before Level.",
            Some(Hit::Page(Page::Resonance(_)))=>"Edit the resonator and choose its position in the signal path.",
            Some(Hit::Page(Page::OscMod(_)))=>"Set oscillator sync, drive and curve, or route phase, FM and ring modulation between oscillators and Noise.",
            Some(Hit::Page(Page::Unison(_)))=>"Edit sub and upper companions, per-oscillator voice spread and analog pitch drift.",
            Some(Hit::Offset(target, v))=>{
                let coeff=self.controls.view_design().offsets.coeff(target, v);
                let (name, slot, extra) = match target {
                    crate::unison::SpreadRow::Osc { row, stack, .. } => (
                        SPREAD_LABELS[row],
                        if stack { "lane" } else { "voice" },
                        "Dots on active lanes show blended offsets.",
                    ),
                    crate::unison::SpreadRow::AmpTiming => (
                        "Amp timing",
                        "voice",
                        "Shared across Env 1–4.",
                    ),
                    crate::unison::SpreadRow::FilterCutoff(j) => (
                        ["F1 cutoff", "F2 cutoff", "F3 cutoff"][j],
                        "voice",
                        "Per-voice cutoff offset for this filter.",
                    ),
                };
                return format!("{name} {slot} {:02}    {:+.1}% of spread    Drag vertically or scroll. Hold Shift for fine changes. {extra}", v+1, coeff*100.);
            }
            Some(Hit::OscNoiseColor(_, i)) => match i {
                0 => "White noise — flat spectrum across all frequencies.",
                1 => "Pink noise — −3 dB/octave warm spectrum.",
                2 => "Brown noise — −6 dB/octave deep rumble.",
                _ => "Crackle — sparse high-voltage impulses shaped by Density.",
            },
            Some(Hit::Reveal(Value::Knob(k))) if self.page == Page::Filters && FILTER_TONES.iter().any(|&t| k == t + 4) => "Open this filter’s Return control to set how much sound goes back through it.",
            Some(Hit::FilterExpand(_)) => "Expand this filter to edit its response, four-corner core pad, drive and feedback.",
            Some(Hit::FilterBypass(j)) if self.controls.design.read().bypass.filters[j] => "Turn this filter back on with its saved settings. Applies to all scenes.",
            Some(Hit::FilterBypass(_)) => "Bypass this filter in every scene. Sound still passes through to the mix and the next filter.",
            Some(Hit::FilterDrivePlace(_)) => "Switch this filter’s Drive stage between Pre-filter and Post-filter.",
            Some(Hit::Page(Page::Filters))=>"Open Filters to edit all three responses, core blends, input sends and feedback.",
            Some(Hit::Page(Page::Paths))=>"Trace oscillators, filter sends, Resonance, Pre/Post-FX EQs and direct audio to Out. Select a node to edit it.",
            Some(Hit::EqPoint(..))=>"Drag vertically for gain. Move the bell horizontally for frequency and scroll over it for Q.",
            Some(Hit::Fullscreen) => pleasant_ui::editor::FULLSCREEN_HELP,
            Some(Hit::Theme) => "Cycle dark, light and system appearance.",
            Some(Hit::FinishRouting) if self.selected.is_some() => "Click or press Tab to return to control values. Tab again resumes depth editing.",
            Some(Hit::Engine(_))=>"Choose this oscillator’s engine across all scenes. Sampler blends straight playback into granular clouds with Cloud.",
            Some(Hit::Reveal(Value::Knob(BODY))) if self.page == Page::Paths =>"Edit Resonance and place it before, after or in parallel with the filters.",
            Some(Hit::Page(Page::Oscillators(_)))=>"Select the oscillator to edit its engine on the right. Drag a modulator onto a control to assign it.",
            Some(Hit::Oscillator(_)) if self.page == Page::Paths => "Live waveform across playing voices before the filter sends. Click to edit the oscillator.",
            Some(Hit::Oscillator(_))=>"Highlight this oscillator in the stack on the left.",
            Some(Hit::Import)=>"Import a mono or stereo WAV of up to 1,200,000 frames. The project embeds the sound.",
            Some(Hit::Generator(4)) if self.page_gesture().is_some() => "Edit the expression. Use v for velocity, z for pressure and s for slide. Enter applies it. Escape cancels.",
            Some(Hit::Generator(4))=>"Edit a formula, e.g. tri(3*t+x*d)*v. Enter selects Formula mode. An empty expression restores the default.",
            Some(Hit::Generator(_))=>"Choose a mode, then draw. Its macro knob controls speed. Formula uses Macro 1 and 2 for phase modulation.",
            Some(Hit::MotionGraph)=>"Draw the 16 segments. Gated holds at segment 12 until release. Drag the macro label onto a knob or scene.",
            Some(Hit::OrbitButton(4)) if self.orbit_latch()=>"Turn off mouse follow. Orbit will hold its position until you drag again.",
            Some(Hit::OrbitButton(4))=>"Latch Orbit to the mouse. Move over the graph to blend without dragging.",
            Some(Hit::OrbitLock(OrbitLockKind::MouseLatch)) if self.controls.orbit_locks.read().mouse_latch => "Mouse latch is locked. Loading presets keeps your mouse follow state.",
            Some(Hit::OrbitLock(OrbitLockKind::MouseLatch)) => "Lock Mouse latch so loading presets keeps mouse follow enabled.",
            Some(Hit::OrbitLock(OrbitLockKind::OrbitPlayback)) if self.controls.orbit_locks.read().orbit_playback => "Orbit playback, path and planets are locked across preset loads.",
            Some(Hit::OrbitLock(OrbitLockKind::OrbitPlayback)) => "Lock Orbit playback settings, recorded path and planet positions across preset loads.",
            Some(Hit::OrbitTogglePanel(OrbitPanel::Presets)) => "Close the preset browser. Click the preset name to reopen it.",
            Some(Hit::OrbitTogglePanel(OrbitPanel::Motion)) => "Show path settings and six motion sources. Drag a source to an Orbit axis.",
            Some(Hit::OrbitTogglePanel(OrbitPanel::Biospheres)) => "Choose this scene’s biosphere. The sound shapes its terrain and atmosphere.",
            Some(Hit::Biosphere(_)) => "Set this scene’s biosphere. Save the preset to keep the choice with the sound.",
            Some(Hit::OrbitTogglePanel(OrbitPanel::LoadParts)) => "Choose which sections load from a preset, keep patch tails, or override voicing (Saved / Poly / Mono / Legato).",
            Some(Hit::OrbitClearSky) => "Hide or restore floating panels over the galaxy.",
            Some(Hit::OrbitView(false)) => "Return to the current patch and its galaxy without reloading the sound.",
            Some(Hit::OrbitView(true)) => "Galaxy view — zoom out to all galaxies, or drag onto piano keys to load darker (left) or brighter (right) presets.",
            Some(Hit::OrbitPresetSort) if self.browser.sort_by_brightness => "Sorted darkest to brightest by cached sonic brightness. Click for A–Z.",
            Some(Hit::OrbitPresetSort) => "Sort presets darkest to brightest using cached sonic brightness.",
            Some(Hit::PresetHeader) => "Toggle the Orbit preset browser.",
            Some(Hit::Page(Page::Orbit)) => "Open Orbit. Click a planet to solo it, its name to cue it or drag the name to blend.",
            Some(Hit::AtlasGalaxy(i)) => {
                if let Some(bank) = self.browser.banks.get(i) {
                    return format!(
                        "{} galaxy. Click to enter, or drag onto any piano key to grab darker (left) or brighter (right) presets.",
                        bank.label()
                    );
                }
                "Click to enter this galaxy, or drag onto any piano key to grab darker or brighter presets."
            }
            Some(Hit::OrbitPad) if !self.compact_orbit() && self.orbit_latch() => "3D Orbit follows the mouse. Hold Shift to move a planet or knot. Right-drag to rotate the camera. Scroll to zoom.",
            Some(Hit::OrbitPad) if !self.compact_orbit() => "Drag on the 3D ecliptic to blend scenes. Shift-drag a planet or knot. Right-click a planet to exclude it. Right-drag space to rotate the camera. Scroll to zoom.",
            Some(Hit::OrbitPad) if self.orbit_latch()=>"Orbit follows the mouse. Hold Shift to move a planet or path point without changing the blend.",
            Some(Hit::OrbitPad)=>"Drag from the centre towards a scene to blend it in. Shift-drag a planet or path point to move it. Right-click a planet to exclude it.",
            Some(Hit::GalaxyPreset(i)) => {
                self.ensure_galaxy_neighbors();
                return self
                    .galaxy
                    .borrow()
                    .neighbor(i)
                    .map(paint::galaxy::neighbor_tooltip)
                    .unwrap_or_else(|| "Click to warp to this preset in the galaxy.".into());
            }
            Some(Hit::GalaxySpace) if self.browsing_galaxy() && !self.orbit_panels.clear => "Click a star to load a patch. The controls on the right still play your current patch. Click Solar to return to it.",
            Some(Hit::GalaxySpace) => "Click any nearby star to warp to that preset. Drag interstellar space to orbit camera, scroll to zoom, double-click to reset view.",
            Some(Hit::InspectBack)=>"Return to the previous parameter and its input list.",
            Some(Hit::EditGroup(ModGroup::Macros)) => "Open Macros 1–4 to edit math operations, drawable generators and formulas.",
            Some(Hit::EditGroup(ModGroup::Lfos)) => "Open LFO 1–4 to edit curves, rates, tempo sync, audio rate and stereo phase.",
            Some(Hit::EditGroup(ModGroup::AmpEnvs)) => "Open Env 1–4. Set Link to 100% to edit the shared shape or lower it to edit the four independent shapes.",
            Some(Hit::EditGroup(ModGroup::ModEnvs)) => "Open Env 5–8 to edit multi-stage curves, hold and loop points, and timing.",
            Some(Hit::EditGroup(ModGroup::Random)) => "Open Sample hold and Smooth random traces and rate controls.",
            Some(Hit::EditGroup(ModGroup::Expression)) => "Open Velocity, Pressure and Slide shapers (Direct, Shaped or Formula).",
            Some(Hit::EditGroup(ModGroup::Inputs)) => "Open Inputs to configure Main and Aux buses, voice trigger and audio routing.",
            Some(Hit::MotionExpand(s)) => return format!("Expand {} to edit its controls.", SOURCES[s]),
            Some(Hit::Reveal(Value::Knob(BLEND_X))) if self.page == Page::Paths => "Gain reaching the mix after the serial send and filter blend. Click to edit the blend.",
            Some(Hit::Reveal(Value::Knob(SERIES | PATHS))) if self.page == Page::Paths => "Share of this filter’s output sent to the next filter in the chain. Click to edit the link.",
            Some(Hit::Reveal(Value::Knob(k))) if self.page == Page::Paths && FILTER_MIX.contains(&k) => "Wet signal mixed with the dry input at this filter. Click to edit the mix.",
            Some(Hit::Reveal(Value::Knob(k))) if self.page == Page::Paths && is_send(k) => "Open this send in Filters. Each oscillator and the shared feed have independent sends to all three filters.",
            Some(Hit::Reveal(Value::Knob(AUX))) if self.page == Page::Paths => "Open Noise to choose the source, level and sends to all three filters.",
            Some(Hit::Reveal(Value::Knob(IN_THRU_LEVEL))) if self.page == Page::Paths => "Set the direct Main send to Effects in Inputs. This path works without a note and bypasses the source envelopes and voice filters.",
            Some(Hit::Reveal(Value::Knob(BODY_EXT_EXCITE))) if self.page == Page::Paths => "Set how much of the input excites the resonators.",
            Some(Hit::Reveal(Value::Knob(OUT))) if self.page == Page::Paths => "Highlight the output level in the header.",
            Some(Hit::Reveal(_))=>"Show the destination without changing its value or the current cue.",
            Some(Hit::OrbitButton(1)) if crate::studio::pick(self.sound().knobs[199],6)==0=>"Play the recorded path in Loop mode.",
            Some(Hit::OrbitButton(1)) if self.controls.design.read().pad.paused=>"Resume the path from the paused position.",
            Some(Hit::OrbitButton(1))=>"Pause the recorded path at its current position.",
            Some(Hit::OrbitButton(6)) if self.controls.design.read().pad.closed=>"Open the recorded Orbit path instead of smoothly connecting end to start.",
            Some(Hit::OrbitButton(6))=>"Close the recorded Orbit path with a smooth Bezier segment from end back to start.",
            Some(Hit::OrbitButton(7)) if self.controls.design.read().pad.per_voice=>"Per-voice Orbit is on. Each note starts and advances its own orbit independently.",
            Some(Hit::OrbitButton(7))=>"Switch Orbit between global shared motion and independent per-voice motion on each note.",
            Some(Hit::OrbitButton(2))=>"Orbit playback, speed, jitter, note offset, per-voice, close loop and reset.",
            Some(Hit::OrbitButton(3))=>"Centre Orbit, restore the five planets and clear the recorded path.",
            Some(Hit::Period)=>"Choose the number of samples in each wavetable cycle before import. One cycle uses the entire file.",
            Some(Hit::Restore) if matches!(self.page,Page::Oscillators(j) if self.engines()[j].file())=>"Clear this oscillator’s WAV. Sample, Granular and Resynthesis share the file.",
            Some(Hit::Restore)=>"Replace this oscillator’s edited frames with its factory wavetable.",
            Some(Hit::DuplicateFrame)=>"Insert a copy immediately after this frame, up to 60 frames.",
            Some(Hit::DeleteFrame)=>"Remove this frame. Undo restores it.",
            Some(Hit::OscBypass(_)) => "Bypass this oscillator across all scenes, including its modulation output. Click again to restore it.",
            Some(Hit::NoiseBypass) => "Toggle the Noise or input feed across all scenes, including its filter sends and oscillator modulation routes.",
            Some(Hit::OscModBypass) => "Toggle Phase, FM, Ring, Sync and Fold across all scenes. Oscillator sample rates stay active.",
            Some(Hit::ResonanceBypass) => "Toggle the resonator across all scenes. Bypassing it passes the dry signal through in any placement.",
            Some(Hit::OscRate(_))=>"Choose this oscillator’s processing rate. Higher rates reduce aliasing and use more CPU.",
            Some(Hit::Frame(_))=>"Click, drag or scroll to select a frame to draw. The position marker follows the sounding blend.",
            Some(Hit::Wavetable(tool))=>tool.help(),
            Some(Hit::Pencil) if self.assets.mode==TableTool::Levels=>"Draw harmonic levels from silence to full. Release to apply, or press Escape to cancel.",
            Some(Hit::Pencil) if self.assets.mode==TableTool::Phase=>"Draw phase for audible harmonics from −180° to +180°. The center line is zero.",
            Some(Hit::Pencil)=>"Draw a waveform for the selected frame. Release to rebuild the table, or press Escape to discard the stroke.",
            Some(Hit::Insert(_))=>"Drag to reorder effects. Solo edits the selected scene’s order.",
            Some(Hit::History(false))=>"Undo the last editor change, including a preset load. Each drag is one step.",
            Some(Hit::History(true))=>"Redo a change undone in this editor session.",
            Some(Hit::Page(Page::Library)) if self.page==Page::Library=>"Close presets and return to the previous page.",
            Some(Hit::Page(Page::Library))=>"Browse presets and edit voicing, glide, expression, tuning and MIDI assignments.",
            Some(Hit::GlideCurve)=>"Choose how pitch travels between notes. Steps divides the interval into four equal jumps.",
            Some(Hit::Voicing(None))=>"Use the current patch’s saved voice mode now and follow each preset you load.",
            Some(Hit::Voicing(Some(_)))=>"Override this patch and subsequent loads. Poly plays chords, Mono retriggers and Legato keeps envelopes running on overlap.",
            Some(Hit::Priority)=>"Choose the newest, lowest or highest held note for Mono and Legato. Releasing it brings back the next eligible note.",
            Some(Hit::GlideMode)=>"Constant time takes the same duration for every interval. Constant rate sets the time to glide one octave.",
            Some(Hit::Takeover)=>"Follow tracks the member throughout. Hold on reuse freezes older notes when a new one starts. Hold on release also freezes on key-up. Master expression stays live.",
            Some(Hit::Zone)=>"Choose MPE off, lower zone (master channel 1) and upper zone (master channel 16).",
            Some(Hit::Range)=>"Set the member-channel pitch bend range in semitones. The master channel bends two semitones.",
            Some(Hit::Scale(true))=>"Load a Scala .scl scale anchored at A4 (440 Hz). The tuning is saved with the preset.",
            Some(Hit::Scale(false))=>"Return to twelve-tone equal temperament.",
            Some(Hit::Fav(_))=>"Toggle favourite for this preset. Saved in the local preset index.",
            Some(Hit::Damaged(i)) => {
                if self.browser.entries.get(self.browser.first + i).is_some_and(|p| self.browser.is_damaged(p)) {
                    "Remove this preset from Damaged presets.json."
                } else {
                    "Mark this preset as damaged without loading it. Click again to remove it from Damaged presets.json."
                }
            }
            Some(Hit::KeepPatchTails)=>"Let the previous patch’s held and released notes finish in their original sound. New notes use the newly loaded patch.",
            Some(Hit::PresetBank) if self.orbit_expanded => "Choose a galaxy, or drag onto any piano key to load darker (left) or brighter (right) presets.",
            Some(Hit::PresetBank) => "Choose a factory or user galaxy. Scroll long lists or use the arrow keys and Enter.",
            Some(Hit::NewBank) => "Create a galaxy under Music/Tableau/Presets. Use Save as or Import to add sounds.",
            Some(Hit::FilterTag(_))=>"Toggle this tag filter chip. Right-click to solo this tag.",
            Some(Hit::FilterFav)=>"Show only favourited presets.",
            Some(Hit::FilterAll)=>"Clear galaxy, tag and favourite filters.",
            Some(Hit::FilterMode)=>"Switch tag matching between Any (OR) and All (AND).",
            Some(Hit::EditPresetTags)=>"Edit tags for the selected preset. Right-click a different row to select it without loading.",
            Some(Hit::LoadPart(_))=>"Include or exclude this section when loading a preset. Right-click to solo this section.",
            Some(Hit::LoadAll)=>"Toggle all load-part chips on or off.",
            Some(Hit::Search)=>"Search presets by name, galaxy or tag.",
            Some(Hit::ClearSearch)=>"Clear the search query.",
            Some(Hit::SaveDirect)=>"Save the current sound and playing mode in its original user galaxy. Factory sounds save to User presets.",
            Some(Hit::ImportPreset)=>"Import a .tableau file into the selected user galaxy or User presets and load the enabled parts.",
            Some(Hit::LibraryOption(option))=>match option{
                LibraryControl::Target=>"Choose a macro or scene for MIDI learn.",
                LibraryControl::Learn=>"Arm, then move the MIDI controller you want to assign. Click again to cancel.",
                LibraryControl::Clear=>"Clear the selected MIDI assignment.",
            },
            Some(Hit::Save)=>"Save a copy with the current playing mode in the selected user galaxy or User presets. Type a name and press Enter.",
            Some(Hit::Preset(_)) if self.orbit_expanded => {
                let mask = self.browser.load_parts;
                return if mask == LOAD_ALL {
                    "Load this preset. Use ↑/↓ to browse. Undo restores the previous sound.".into()
                } else if mask == 0 {
                    "Enable at least one load-part chip before clicking a preset.".into()
                } else {
                    format!(
                        "Load {} of {} parts from this preset. Use ↑/↓ to browse.",
                        mask.count_ones(),
                        LOAD_PARTS.len()
                    )
                };
            }
            Some(Hit::Preset(_))=>{
                let mask = self.browser.load_parts;
                return if mask == LOAD_ALL {
                    "Load this preset. Use ↑ and ↓ to browse or right-click to select it for Edit Tags. Undo restores the previous sound.".into()
                } else if mask == 0 {
                    "Enable at least one load-part chip before clicking a preset.".into()
                } else {
                    format!(
                        "Load {} of {} parts from this preset. Use ↑ and ↓ to browse. Right-click to select it for Edit Tags.",
                        mask.count_ones(),
                        LOAD_PARTS.len()
                    )
                };
            }
            Some(Hit::Refresh)=>"Refresh the preset list and index from Music/Tableau/Presets.",
            Some(Hit::Page(Page::Effects)) if self.page == Page::Paths && self.hover.is_some_and(|(x,y)| point_in_rect(x,y,PATH_FX)) => "The synth and Direct input meet here. Open the stereo effects rack before Out.",
            Some(Hit::Page(Page::Effects))=>"Edit the stereo effects chain. Drag an effect by its name to change the processing order.",

            Some(Hit::RouteOption(OptionKey::Scope)) => "Global moves the chord together. Per note follows each voice’s own modulation.",
            Some(Hit::RouteOption(OptionKey::Polarity)) => "Unipolar moves from the knob position in one direction. Bipolar moves to either side of it.",
            Some(Hit::RouteOption(OptionKey::Bypass)) => "Silence or restore this connection without changing its depth.",
            Some(Hit::RouteOption(OptionKey::Remove)) => "Remove this connection and reset its routing options.",
            Some(Hit::MorphJump) if self.matrix.first()==0 => "Return to the previous sound position and selected connection.",
            Some(Hit::MorphJump) => "Jump to the five scene morphs at the top of the matrix.",
            Some(Hit::Response(k)) => {
                let (s, i, scene) = routing::parts(k);
                let d = self.controls.design.read();
                let mode = if scene { d.scene[s][i] } else { d.map(s, i) };
                let label = MAPS.get(mode as usize).copied().unwrap_or("Custom");
                return format!("{label} response for {}. Click to choose a curve or draw your own.", SOURCES[s]);
            }
            Some(Hit::Via(_))=>"Drop a source here to scale this route from zero to full depth. Click to choose a source or right-click for Direct.",
            Some(Hit::Silence(_))=>"Mute or restore this route across the preset without changing depth.",
            Some(Hit::Delete(Value::Depth(..))) if self.controls.solo().is_some()=>"Remove this sound assignment from the soloed scene.",
            Some(Hit::Delete(_))=>"Remove this assignment. Sound depths change in Live. Scene assignments clear across the preset.",
            Some(Hit::Timing)=>"Switch between routing and timing for these same connections. Up to 32 can have independent smoothing and steps.",
            Some(Hit::TimingValue(_,2))=>"Choose the number of levels before smoothing. Right-click turns steps off.",
            Some(Hit::TimingValue(_,1))=>"Asymmetric persistence: decay time in ms when the source falls. Match rise uses the Rise time.",
            Some(Hit::TimingValue(_,0))=>"Rise smoothing time in ms for this connection only. Right-click for Off.",
            Some(Hit::AmpMode)=>"Envelope uses ADSR × velocity. Touch (Z) swells continuously from Pressure. Blend combines strike transient and Touch sustain.",
            Some(Hit::TouchPersist)=>"Decay persistence time in ms when releasing Pressure in Touch or Blend amp mode.",
            Some(Hit::ExpressiveSetup)=>"One-click setup: Blend amp, MPE lower zone, Bow Swell on Pressure routed Per note to Gravity 2.",
            Some(Hit::ProbExcite(ProbExciteControl::Enabled))=>"Toggle probabilistic re-excitation across held and sustained voices.",
            Some(Hit::ProbExcite(ProbExciteControl::Target))=>"Cycle re-excitation target: All, Envelopes, Resonator strike, or Grain bursts.",
            Some(Hit::ProbExcite(ProbExciteControl::Rate))=>"Cycle base re-excitation rate in Hz before Pressure and chord scaling.",
            Some(Hit::ProbExcite(ProbExciteControl::Probability))=>"Cycle chance that each scheduled interval emits a re-excitation.",
            Some(Hit::ProbExcite(ProbExciteControl::Regularity))=>"Cycle timing regularity from rain-like stochastic (0%) to steady clock (100%).",
            Some(Hit::ProbExcite(ProbExciteControl::Drive))=>"Cycle how strongly held-note Pressure accelerates rate and lifts probability.",
            Some(Hit::ProbExcite(ProbExciteControl::Quantize))=>"Cycle maximum BPM rhythmic grid quantization controlled by Slide.",
            Some(Hit::BodyTopology)=>"Single runs all modes on Body A. Parallel feeds Exciter into A+B with bidirectional coupling. Serial feeds Exciter through A into B.",
            Some(Hit::BodyPlace)=>"Place resonator after filters (default), before filters, or in parallel with the filter rack.",
            Some(Hit::CaptureBody)=>"Analyze the latest buffered audio into tracked resonator modes with frequency, gain, and RT60 decay.",
            Some(Hit::ClearBody)=>"Clear the captured body profile and return to the parametric material modes.",
            Some(Hit::GestureMode)=>"Direct passes the input unchanged. Shaped and Formula process it for every route from this source.",
            Some(Hit::GestureRecipe)=>"Load a shaping preset for all routes from this source.",
            Some(Hit::GestureDriver)=>"Primary expressive signal feeding this gesture shaper.",
            Some(Hit::GestureCombine)=>"How Curve, Key (X) tilt and Slide (Y) combine into the gesture output.",
            Some(Hit::GestureRise)=>"Attack rise smoothing time in ms for this gesture output.",
            Some(Hit::GesturePersist)=>"Asymmetric persistence decay time in ms when the gesture falls.",
            Some(Hit::GestureBar(0))=>"Move left for a faster response or right for a more gradual response. Shift-drag for fine changes.",
            Some(Hit::GestureBar(1))=>"Move left to favour bass notes or right to favour treble. Shift-drag for fine changes.",
            Some(Hit::GestureBar(2))=>"Move left to invert Slide or right to increase its effect. Centre is neutral. Shift-drag for fine changes.",
            Some(Hit::ActiveFilter)=> "Filter by the last selected source. Click a source tile to change the filter.",
            Some(Hit::Page(Page::Active))=>"Inspect all assignments, including muted and paused routes. Drag a source to Via to control another route's depth.",
            Some(Hit::EnvMarker(_,true))=>"Choose the first point in the loop. Playback repeats from here to Hold until release.",
            Some(Hit::EnvMarker(_,false))=>"Choose the sustain point. On key release, follow the remaining points from the current level.",

            Some(Hit::Speed(_))=>"Drag horizontally for free timing. Select Hz to leave tempo sync.",
            Some(Hit::Lfo(4..,LfoButton::Mode))=>"Sustain waits at Hold. Loop repeats from the selected start until release. Once plays through.",
            Some(Hit::Curve(_))=>"Click to add a point. Drag points or hollow bend handles. Shift snaps points to the grid. Right-click removes a point or straightens a bend.",
            Some(Hit::Lfo(_,LfoButton::Custom))=>"Switch between your editable curve and the continuous Shape control. Your drawing is retained.",
            Some(Hit::Lfo(_,LfoButton::Division))=>"Choose free rate or a host tempo division. Playback uses 120 BPM when tempo is unavailable.",
            Some(Hit::Lfo(_,LfoButton::Mode))=>"Restart on a new note, run freely across notes, or hold the end of a single cycle.",
            Some(Hit::Lfo(_,LfoButton::Key))=>"Track pitch from middle C. Each octave doubles or halves the LFO rate.",
            Some(Hit::Lfo(_,LfoButton::Stereo))=>"Offset the right channel’s LFO phase in 45 degree steps, including its scene routes.",
            Some(Hit::Lfo(_,LfoButton::Reset))=>"Restore this LFO’s original curve and playback options.",
            Some(Hit::Page(Page::Motion(MAIN_MOD | AUX_MOD))) => "Open Inputs and focus the selected bus.",
            Some(Hit::Page(Page::Motion(s))) if AMP_SOURCES.contains(&s) => "Open the four amp envelopes to edit destinations, Add or Multiply, retrigger and shape.",
            Some(Hit::Page(Page::Motion(_)))=>"Edit LFO curves, timing, stereo phase, modulation envelopes and random rates.",
            Some(Hit::Page(Page::Matrix)) => "Scroll through scene and sound destinations. Drag a cell to edit or right-click to clear.",
            _ if self.orbit_expanded => "Click nearby stars to warp presets. Drag space to orbit camera, scroll to zoom. Escape returns to the editor.",
            _ if self.selected.is_some() => "Drag right or up to increase depth. Click another source to switch. Press Tab to return to control values.",
            _ if self.controls.solo().is_some()=>"Solo edits the scene directly. Gravity inputs are paused. Press Escape to hear the full mix.",
            _ if !self.orbit_expanded && self.armed.is_some() => "Choose a scene or edit the sound, then press Save to replace the armed scene.",
            _ if self.page == Page::Library => "Use ↑ and ↓ to browse presets. Choose As saved to follow each patch’s voicing. Click the logo or cog to return.",
            _ => "Drag a source onto a knob or scene, or hover over a source and press Tab to edit depths.",
        }.into()
    }
}
impl Surface {
    fn begin_orbit(&self, cx: &mut EventContext) {
        for j in 196..198 {
            Value::Knob(j).start(self, cx);
        }
    }

    pub(super) fn track_orbit(&mut self, cx: &mut EventContext, e: &WindowEvent, x: f32, y: f32) {
        let moving = matches!(e, WindowEvent::MouseMove(..));
        if moving
            && self.orbit_latch()
            && self.drag.is_none()
            && !self.record_path
            && !cx.modifiers().shift()
            && self.rename.is_none()
            && self.expression.is_none()
            && self.browser.tag_editor.is_none()
            && !self.group_menu
            && self.hit_at(x, y) == Some(Hit::OrbitPad)
        {
            if !self.orbit_tracking {
                if self.orbit_has_playback() {
                    self.orbit_manual_override = true;
                } else {
                    self.orbit_manual_override = false;
                    self.history.staged =
                        Some(crate::program::Edit::sound(&self.controls));
                    self.begin_orbit(cx);
                }
                self.orbit_tracking = true;
            }
            self.plot_edit(cx, 6, x, y);
            if !self.orbit_manual_override {
                self.history.commit();
            }
        } else if self.orbit_tracking
            && (moving
                || matches!(
                    e,
                    WindowEvent::MouseLeave
                        | WindowEvent::FocusOut
                        | WindowEvent::MouseDown(_)
                        | WindowEvent::KeyDown(..)
                ))
        {
            if self.orbit_manual_override {
                self.orbit_manual_override = false;
                self.set_orbit_manual(None);
            } else {
                for i in [196, 197] {
                    Value::Knob(i).end(self, cx);
                }
            }
            self.orbit_tracking = false;
        }
    }

    fn near_node(&self, x: f32, y: f32) -> Option<usize> {
        if !self.compact_orbit() {
            let pad = self.controls.design.read().pad;
            let bank = self.controls.bank.read();
            let gravity = self.controls.weights();
            let f = self.monitor.frame.read();
            let amounts = self.scene_weights(&bank, &self.sound(), &f);
            return self
                .galaxy
                .borrow()
                .near_planet_3d(WIDE_ORBIT, &pad, &bank, &gravity, &amounts, x, y);
        }
        self.controls.design.read().pad.nodes.iter().position(|&v| {
            let (a, b) = orbit_screen(self.orbit_graph(), v);
            (x - a).hypot(y - b) < 12.
        })
    }
    fn plot_edit(&mut self, cx: &mut EventContext, action: usize, x: f32, y: f32) {
        let v = if action == 8 {
            let graph = generator_graph_rect(self.generator(), self.expression.is_some());
            [
                ((x - graph.0) / graph.2).clamp(0., 1.),
                ((y - graph.1) / graph.3).clamp(0., 1.),
            ]
        } else if !self.compact_orbit() && action != 7 {
            let Some(uv) = self
                .galaxy
                .borrow()
                .active_camera()
                .unproject_ecliptic(WIDE_ORBIT, x, y)
            else {
                return;
            };
            [uv[0].clamp(0., 1.), uv[1].clamp(0., 1.)]
        } else {
            let graph = self.orbit_graph();
            [
                ((x - graph.0) / graph.2).clamp(0., 1.),
                ((y - graph.1) / graph.3).clamp(0., 1.),
            ]
        };
        match action {
            i if i < SLOTS.len() => self.controls.design.write().pad.nodes[i] = v,
            idx if (11..11 + crate::studio::ORBIT_POINTS).contains(&idx) => {
                let mut d = self.controls.design.write();
                d.pad.path[idx - 11] = v;
                d.pad.rebuild_bends();
            }
            6 => {
                if self.orbit_manual_override {
                    self.set_orbit_manual(Some(v));
                    return;
                }
                for (j, n) in v.into_iter().enumerate() {
                    Value::Knob(196 + j).set(self, cx, n);
                }
                return;
            }
            7 => {
                let key = knot(x);
                self.inspector.set(Value::Knob(key));
                Value::Knob(key).set(self, cx, (1. - (y - TRANSFER.1) / TRANSFER.3).clamp(0., 1.));
                return;
            }
            8 => {
                let j = self.generator();
                let mut d = self.controls.design.write();
                let g = &mut d.generators[j];
                if g.mode == 0 {
                    g.mode = 1;
                }
                g.points[crate::studio::pick(v[0], 17)] = ((1. - v[1]) * 255.).round() as u8;
            }
            9 => {
                let start = *self
                    .record_start
                    .get_or_insert_with(std::time::Instant::now);
                let elapsed = start.elapsed().as_secs_f32();
                if let Some(&(last_t, last_v)) = self.record_samples.last() {
                    // Preserve deliberate holds/pauses before moving again.
                    if elapsed - last_t > 0.035 {
                        self.record_samples.push(((elapsed - 0.016).max(last_t), last_v));
                    }
                }
                self.record_samples.push((elapsed, v));
                self.controls.design.write().pad.record_point(v);
                self.set_orbit_manual(Some(v));
            }
            _ => return,
        }
        self.bank_edited(cx);
    }
}

#[cfg(test)]
mod drag_axis_tests {
    use super::*;

    #[test]
    fn axis_lock_prevents_diagonal_double_speed_and_relocks_on_turn() {
        let mut lock = AxisLock::default();
        lock.reset((100., 100.));
        // Diagonal drag biased horizontally (dx=+4, dy=+1 per step -> up is smaller).
        let mut total = 0.;
        for i in 1..=10 {
            total += lock.step(100. + i as f32 * 4., 100. - i as f32 * 1.);
        }
        assert!(
            (total - 40.).abs() < 0.01,
            "horizontal lock should match horizontal travel (40), got {total}"
        );
        // Small incidental vertical wobble while dragging left must not flip or add movement.
        let left = lock.step(134., 92.); // dx=-6, dy=-2
        assert!((left - (-6.)).abs() < 0.01);
        // Deliberate switch from horizontal to upward vertical drag unlocks & relocks Vertical.
        let mut switched = 0.;
        for step in 1..=6 {
            switched += lock.step(134., 92. - step as f32 * 4.);
        }
        assert!(
            switched > 18.,
            "deliberate upward turn should unlock and drive positive vertical delta, got {switched}"
        );
    }

    #[test]
    fn drag_adjust_preserves_axis_lock_across_zero_delta_wobble() {
        let monitor = std::sync::Arc::new(Monitor::default());
        let kb = Rc::new(PlayableKeyboard::new(monitor.keyboard.clone(), || {}));
        let mut ui = Surface::new(std::sync::Arc::new(Controls::default()), monitor, kb);
        let mut cx = Context::default();
        let target = Element::new(&mut cx).entity();
        let mut ev = EventContext::new_with_current(&mut cx, target);
        ui.controls.set_solo(Some(0));
        let key = Value::Knob(CUTOFF);
        let start = (200., 200.);
        ui.drag_axis.reset(start);
        ui.drag = Some(Drag::Adjust {
            key,
            last: start,
            n: 0.5,
            started: false,
        });
        // Small initial diagonal (< 5 px) returns delta == 0; last must still advance so
        // the next step accumulates cleanly instead of resetting AxisLock.
        ui.input(&mut ev, &WindowEvent::MouseMove(203., 199.), 203., 199.);
        ui.input(&mut ev, &WindowEvent::MouseMove(208., 198.), 208., 198.);
        let after_horiz = match ui.drag {
            Some(Drag::Adjust { n, .. }) => n,
            _ => panic!("expected Drag::Adjust"),
        };
        assert!(after_horiz > 0.5, "horizontal lock should engage after small diagonal");
        // Pure vertical wobble (dx == 0, dy == +3) while locked Horizontal returns delta == 0
        // and must NOT reset AxisLock or change value.
        ui.input(&mut ev, &WindowEvent::MouseMove(208., 195.), 208., 195.);
        ui.input(&mut ev, &WindowEvent::MouseMove(208., 192.), 208., 192.);
        let after_wobble = match ui.drag {
            Some(Drag::Adjust { n, .. }) => n,
            _ => panic!("expected Drag::Adjust"),
        };
        assert!(
            (after_wobble - after_horiz).abs() < 1e-6,
            "orthogonal wobble must not disturb locked value: {after_horiz} vs {after_wobble}"
        );
        assert_eq!(ui.drag_axis.axis, Some(DragAxis::Horizontal));
    }

    #[test]
    fn solo_negative_space_ignores_open_drawer_and_hud_padding() {
        let monitor = std::sync::Arc::new(Monitor::default());
        let kb = Rc::new(PlayableKeyboard::new(monitor.keyboard.clone(), || {}));
        let mut ui = Surface::new(std::sync::Arc::new(Controls::default()), monitor, kb);
        let mut cx = Context::default();
        let target = Element::new(&mut cx).entity();
        let mut ev = EventContext::new_with_current(&mut cx, target);
        ui.open_page(Page::Orbit);
        ui.orbit_expanded = true;
        ui.orbit_panels.presets = true;
        ui.orbit_panels.biospheres = true;
        ui.controls.set_solo(Some(0));

        // Clicking empty margin inside open preset drawer must NOT exit solo.
        let dx = ORBIT_PRESET_DRAWER.0 + 4.;
        let dy = ORBIT_PRESET_DRAWER.1 + ORBIT_PRESET_DRAWER.3 - 4.;
        ui.input(&mut ev, &WindowEvent::MouseDown(MouseButton::Left), dx, dy);
        assert_eq!(ui.controls.solo(), Some(0));

        // Clicking open sky negative space outside overlays DOES exit solo.
        let sx = ORBIT_CX + 320.;
        let sy = 420.;
        ui.input(&mut ev, &WindowEvent::MouseDown(MouseButton::Left), sx, sy);
        assert_eq!(ui.controls.solo(), None);
    }
}
