use super::*;
use nih_plug::prelude::FloatParam;
use nih_plug_vizia::widgets::util::ModifiersExt;
use pleasant_ui::param;

#[derive(Clone, Copy)]
pub(super) enum Drag {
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
    Speed(usize, f32, f32),
    GestureBar(usize, usize),
    Insert(usize, f32),
    Route(usize),
    Offset {
        osc: usize,
        row: usize,
        voice: usize,
        last: f32,
        changed: bool,
    },
    Graph(usize),
    Frames(usize),
    Position(Value, f32, f32),
    Draw(usize, (usize, f32)),
    Node(usize, usize),
    Bend(usize, usize, f32, f32),
}

// Presets and automation have separate base (1–4) and additional (0–12)
// lane channels. A single drag touches only the channels it changes.
#[derive(Clone, Copy)]
pub(super) struct VoiceDial {
    osc: usize,
    y: f32,
    position: f32,
    initial: [f32; 2],
    values: [f32; 2],
    started: [bool; 2],
    eco: bool,
}

impl VoiceDial {
    fn new(ui: &Surface, osc: usize, y: f32) -> Self {
        let k = ui.sound().knobs;
        let initial = [k[stack(osc)], k[cross(osc) + 3]];
        let eco = ui.controls.design.read().eco;
        let count = if eco {
            lanes(initial[0])
        } else {
            voice_count(osc, &k)
        };
        Self {
            osc,
            y,
            position: count as f32,
            initial,
            values: initial,
            started: [false; 2],
            eco,
        }
    }
    fn keys(self) -> [Value; 2] {
        [
            Value::Knob(stack(self.osc)),
            Value::Knob(cross(self.osc) + 3),
        ]
    }
    fn step(&mut self, ui: &Surface, cx: &mut EventContext, delta: f32) {
        self.position = (self.position + delta).clamp(1., if self.eco { 4. } else { 16. });
        let count = self.position.round();
        let total =
            |v: [f32; 2]| lanes(v[0]) as f32 + if self.eco { 0. } else { (12. * v[1]).round() };
        if count == total(self.values) {
            return;
        }
        let values = if count == total(self.initial) {
            self.initial
        } else {
            [(count.min(4.) - 1.) / 3., (count - 4.).max(0.) / 12.]
        };
        self.write(ui, cx, values);
    }
    fn write(&mut self, ui: &Surface, cx: &mut EventContext, values: [f32; 2]) {
        for (i, key) in self.keys().into_iter().enumerate() {
            if (i == 1 && self.eco) || self.values[i] == values[i] {
                continue;
            }
            if !self.started[i] {
                key.start(ui, cx);
                self.started[i] = true;
            }
            key.set(ui, cx, values[i]);
            self.values[i] = values[i];
        }
    }
    fn finish(self, ui: &Surface, cx: &mut EventContext) {
        for (i, key) in self.keys().into_iter().enumerate() {
            if self.started[i] {
                key.end(ui, cx);
            }
        }
    }
}

fn voice_osc(key: Value) -> Option<usize> {
    (0..3).find(|&j| key == Value::Knob(stack(j)))
}

impl Value {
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
            Self::Knob(i) => ui.sound().knobs[i],
            Self::Depth(s, i) => 0.5 + 0.5 * ui.sound().depth[s][i],
            _ => self.param(&ui.controls).unmodulated_normalized_value(),
        }
    }
    pub(super) fn start(self, ui: &Surface, cx: &mut EventContext) {
        if matches!(self, Self::Knob(_) | Self::Depth(..)) {
            if ui.controls.solo().is_some() {
                return;
            }
            // A multi-axis edit shares one cue-to-Live copy. Host changes
            // are queued until this event returns, so a second copy would
            // overwrite the first axis or the automatic Blend enable.
            if !ui.dirty.get() {
                ui.edit_live(cx);
            }
        }
        param::begin(cx, self.param(&ui.controls).as_ptr());
    }
    pub(super) fn set(self, ui: &Surface, cx: &mut EventContext, n: f32) {
        if let Self::Depth(s, key) = self {
            if let Some(j) = core_axis_filter(key) {
                if (n - 0.5).abs() > 0.000005 && ui.sound().depth[s][key].abs() < 1e-5 {
                    ui.enable_blend(cx, j);
                }
            }
        }
        if let Some(slot) = ui
            .controls
            .solo()
            .filter(|_| matches!(self, Self::Knob(_) | Self::Depth(..)))
        {
            let mut bank = ui.controls.bank.write();
            let Bank { base, slots } = &mut *bank;
            let Some(scene) = slots[slot].as_mut() else {
                return;
            };
            let (dest, reference) = match self {
                Self::Knob(k) => (&mut scene.edits.knobs[k], base.knobs[k]),
                Self::Depth(s, k) => (&mut scene.edits.depth[s][k], base.depth[s][k]),
                _ => unreachable!(),
            };
            let value = self.param(&ui.controls).preview_plain(n);
            *dest = ((value - reference).abs() > 1e-5).then_some(value);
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
        param::end(cx, self.param(&ui.controls).as_ptr());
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
        Some(Hit::EqPoint(i)) => Some(i),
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
            Some(Hit::Source(s) | Hit::EditSource(s)) => s,
            Some(Hit::Curve(j) | Hit::Lfo(j, _) | Hit::Speed(j)) => {
                if j < 2 {
                    j
                } else {
                    j + 13
                }
            }
            Some(Hit::Envelope) => 2,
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

    fn recall(&self, cx: &mut EventContext, cue: usize) {
        let c = &self.controls;
        for m in &c.morph[..SLOTS.len()] {
            if m.amount.unmodulated_normalized_value() != 0. {
                self.dirty.set(true);
                param::set_normalized_once(cx, m.amount.as_ptr(), 0.);
            }
        }
        if cue != self.cue() {
            self.dirty.set(true);
            param::set_normalized_once(cx, c.cue.as_ptr(), c.cue.preview_normalized(cue as i32));
        }
    }

    /// Editing a recalled patch forks it to Live. Only changed host parameters
    /// get gestures. The scene, its source and Base remain intact until Save.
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
            if retired(i) {
                continue;
            }
            write(cx, &dest.knob, sound.knobs[i]);
            for (s, route) in dest.routes.iter().enumerate() {
                write(cx, &route.amount, sound.depth[s][i]);
            }
        }
    }

    fn store_timbre(&self, i: usize) {
        let d = self.controls.design.read();
        let mut lib = self.controls.library.write();
        if lib.capture {
            if let Some(cue) = self
                .controls
                .solo()
                .map(|j| FIRST + j)
                .or_else(|| (self.cue() != LIVE).then(|| self.cue()))
            {
                lib.snapshots[i] = lib.snapshots[cue - 1]
                    .clone()
                    .or_else(|| lib.snapshots[0].clone());
            } else {
                lib.store(i, &d);
            }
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
        if self.cue() != LIVE || self.controls.weights().iter().any(|&w| w > 0.) {
            self.copy_timbre(self.cue());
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
                if c >= FIRST && self.controls.bank.read().slots[c - FIRST].is_some() =>
            {
                Some(Preview::Scene(s, c - FIRST, None))
            }
            _ => destination(h).map(|i| Preview::Sound(s, i, None)),
        }?;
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
            if toggle.unmodulated_plain_value() {
                self.dirty.set(true);
                param::set_normalized_once(cx, toggle.as_ptr(), 0.);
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
        self.orbit_menu = false;
        let from = self.page;
        let page = if page == Page::Library && from == Page::Library {
            self.previous
        } else {
            page
        };
        self.assets.inspect = None;
        if from == page {
            return;
        }
        if let Some(i) = from.section_index() {
            self.last_editor[i] = match from {
                Page::Body => Page::Paths,
                _ => from,
            };
        }
        self.highlight = None;
        self.assets.error = None;
        self.rack_motion.set(None);
        if from == Page::Library {
            self.browser.searching = false;
            self.browser.naming = None;
        }
        if page == Page::Library {
            self.previous = from;
            self.browser.refresh();
        }
        if let Page::Unison(j) | Page::Sources(j) = page {
            self.last_osc = j;
        }
        self.page = page;
        self.slide = (!matches!(
            (from, page),
            (Page::Unison(_), Page::Unison(_)) | (Page::Motion(_), Page::Motion(_))
        ))
        .then(|| (from, std::time::Instant::now()));
        self.animating.set(true);
    }

    fn action(&mut self, cx: &mut EventContext, h: Hit) {
        if matches!(h, Hit::Cue(_) | Hit::Arm(_) | Hit::Cancel) {
            self.controls.set_solo(None);
        }
        if h != Hit::Clear {
            self.confirm_clear = false;
        }
        match h {
            Hit::Timing | Hit::Silence(_) | Hit::ActiveFilter | Hit::Delete(_) => {
                self.active_action(cx, h)
            }
            Hit::History(redo) => self.history_step(cx, redo),
            Hit::Mode(_) | Hit::Scale(_) => self.play_action(cx, h),
            Hit::LibraryOption(_)
            | Hit::Preset(_)
            | Hit::Fav(_)
            | Hit::FilterTag(_)
            | Hit::FilterFav
            | Hit::FilterAll
            | Hit::FilterMode
            | Hit::PresetTag(_)
            | Hit::LoadPart(_)
            | Hit::LoadAll
            | Hit::Search
            | Hit::ClearSearch
            | Hit::SaveDirect
            | Hit::Save
            | Hit::ImportPreset
            | Hit::Refresh => self.library_action(cx, h),
            Hit::Import => {
                if let Page::Sources(osc) = self.page {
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
                if let Page::Sources(osc) = self.page {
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
            Hit::Network(n) => self.network = n,
            Hit::InspectorTiming => self.inspector.timing = !self.inspector.timing,
            Hit::InspectAxis(k) => {
                self.inspector.set(Value::Knob(k));
                self.inspector.pinned = true;
            }
            Hit::Rail(open) => self.inspector.show(open),
            Hit::Pin => self.inspector.pinned = !self.inspector.pinned,
            Hit::InspectScene(i) => self.inspector.inspect_scene(i),
            Hit::InspectBack => self.inspector.back(),
            Hit::EditSource(s) => self.edit_source(s),
            Hit::Reveal(k) => self.reveal(k),
            Hit::Oscillator(j) => self.focus_control(Page::Oscillators, osc_column(j)),
            Hit::Eco => {
                let mut design = self.controls.design.write();
                design.eco = !design.eco;
                drop(design);
                self.bank_edited(cx);
            }
            Hit::EqToggle => {
                self.vocoder_expanded = false;
                self.set_eq_expanded(!self.eq_expanded);
            }
            Hit::VocToggle => {
                self.eq_expanded = false;
                self.vocoder_expanded = !self.vocoder_expanded;
            }
            Hit::RackSlot(slot) => self.focus_rack_slot(slot),
            Hit::OscInputBus(j) => {
                let mut lib = self.controls.library.write();
                lib.input_bus[j] = 1 - lib.input_bus[j];
                drop(lib);
                self.bank_edited(cx);
            }
            Hit::CaptureLive(j, to_table) => {
                let bus = usize::from(self.controls.library.read().input_bus[j] != 0);
                self.monitor
                    .capture_request
                    .store((bus + 1) as u8, std::sync::atomic::Ordering::Relaxed);
                if let Some(slot) = self.monitor.capture_slot.try_read() {
                    if slot.len >= 2 {
                        let clip = std::sync::Arc::new(crate::assets::Clip {
                            name: if bus == 0 {
                                "Captured Main.wav".into()
                            } else {
                                "Captured Aux.wav".into()
                            },
                            rate: slot.rate,
                            analysis: crate::studio::Analysis::new(&slot.pcm[..slot.len], slot.rate),
                            pcm: slot.pcm[..slot.len].to_vec(),
                        });
                        if to_table {
                            let drawing = crate::assets::Drawing::from_clip(&clip, 512);
                            if let Ok(custom) = crate::assets::Custom::try_from(drawing) {
                                *self.controls.edit_table(j) = Some(std::sync::Arc::new(custom));
                                self.controls.library.write().engines[j] = Kind::Table;
                            }
                        } else {
                            *self.controls.edit_clip(j) = Some(clip);
                            self.controls.library.write().engines[j] = Kind::Sample;
                        }
                        self.bank_edited(cx);
                    }
                }
            }
            Hit::InputAction(action) => {
                use crate::input::*;
                let mut d = self.controls.design.write();
                let inp = &mut d.input;
                match action {
                    InputControl::Channel(b) => {
                        let idx = (inp.buses[b].channel as usize + 1) % ChannelMode::ALL.len();
                        inp.buses[b].channel = ChannelMode::ALL[idx];
                    }
                    InputControl::Feature(b) => {
                        let idx = (inp.buses[b].feature as usize + 1) % FeatureMode::ALL.len();
                        inp.buses[b].feature = FeatureMode::ALL[idx];
                    }
                    InputControl::StereoEnv(b) => {
                        inp.buses[b].stereo_env = !inp.buses[b].stereo_env;
                    }
                    InputControl::FreezeRing(b) => {
                        self.monitor
                            .capture_request
                            .store((b + 1) as u8, std::sync::atomic::Ordering::Relaxed);
                    }
                    InputControl::Thru => {
                        let idx = (inp.thru as usize + 1) % ThruMode::ALL.len();
                        inp.thru = ThruMode::ALL[idx];
                    }
                    InputControl::GateSource => {
                        inp.gate_source = 1 - inp.gate_source;
                    }
                    InputControl::GatePitch => {
                        inp.gate_pitch = !inp.gate_pitch;
                    }
                    InputControl::AuxSend => {
                        let idx = (inp.aux_send as usize + 1) % AuxSendSource::ALL.len();
                        inp.aux_send = AuxSendSource::ALL[idx];
                    }
                    InputControl::BodyExcite => {
                        let idx = (inp.body_excite as usize + 1) % BodyExciteSource::ALL.len();
                        inp.body_excite = BodyExciteSource::ALL[idx];
                    }
                    InputControl::ScSource => {
                        let idx = (inp.sc_source as usize + 1) % ScSource::ALL.len();
                        inp.sc_source = ScSource::ALL[idx];
                    }
                    InputControl::VocRouting => {
                        let idx = (inp.vocoder_routing as usize + 1) % VocoderRouting::ALL.len();
                        inp.vocoder_routing = VocoderRouting::ALL[idx];
                    }
                    InputControl::VocStereo => {
                        inp.vocoder_stereo = !inp.vocoder_stereo;
                    }
                    InputControl::SpectralMode => {
                        let idx = (inp.spectral_mode as usize + 1) % SpectralMode::ALL.len();
                        inp.spectral_mode = SpectralMode::ALL[idx];
                    }
                }
                drop(d);
                self.bank_edited(cx);
            }
            Hit::ExpressiveSetup => {
                self.history.staged =
                    Some(Box::new(crate::program::Program::capture(&self.controls)));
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
                let route = &self.controls.connections[connection(GESTURE_1, 1)];
                pleasant_ui::param::set_normalized_once(cx, route.depth.as_ptr(), 1.0);
                pleasant_ui::param::set_normalized_once(cx, route.per_note.as_ptr(), 1.0);
                pleasant_ui::param::set_normalized_once(cx, route.bypass.as_ptr(), 0.0);
                self.bank_edited(cx);
                self.history.commit();
            }
            Hit::GestureMode => {
                if let Some(idx) = self.page_gesture() {
                    let mut d = self.controls.design.write();
                    let g = &mut d.gestures[idx];
                    g.formula_mode = !g.formula_mode;
                    drop(d);
                    self.bank_edited(cx);
                }
            }
            Hit::Generator(i) => {
                if let Some(idx) = self.page_gesture() {
                    if i == 4 {
                        let d = self.controls.design.read();
                        let g = &d.gestures[idx];
                        let seed = if g.formula_mode && !g.formula.text().is_empty() {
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
            Hit::Capture => {
                let d = self.controls.design.read();
                let mut lib = self.controls.library.write();
                lib.capture = !lib.capture;
                if lib.capture && lib.snapshots[0].is_none() {
                    lib.store(0, &d);
                }
                drop(lib);
                drop(d);
                self.bank_edited(cx);
            }
            Hit::FilterFm => {
                let mut d = self.controls.design.write();
                d.filter_fm = !d.filter_fm;
                drop(d);
                self.bank_edited(cx);
            }
            Hit::OrbitButton(0) => {
                self.selected = None;
                self.record_path = !self.record_path;
            }
            Hit::OrbitButton(1) => {
                let manual = crate::studio::pick(self.sound().knobs[199], 6) == 0;
                let mut design = self.controls.design.write();
                design.pad.paused = !manual && !design.pad.paused;
                drop(design);
                if manual {
                    Value::Knob(199).once(self, cx, 0.2);
                }
                self.bank_edited(cx);
            }
            Hit::OrbitButton(2) => self.orbit_menu = !self.orbit_menu,
            Hit::OrbitButton(3) => {
                self.controls.design.write().pad = Default::default();
                self.record_path = false;
                self.bank_edited(cx);
            }
            Hit::DuplicateFrame | Hit::DeleteFrame => {
                if let Page::Sources(osc) = self.page {
                    let mut drawing = self.table_drawing(osc);
                    let n = drawing.cycles.len();
                    let i = self.assets.frame % n;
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
                if let Page::Sources(osc) = self.page {
                    self.table_action(cx, osc, tool);
                }
            }
            Hit::Page(Page::Effects) if self.page == Page::Effects => self.set_eq_expanded(false),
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
            Hit::Theme => {
                prefs().toggle();
            }
            Hit::Solo(i) => {
                if self.controls.bank.read().slots[i].is_some() {
                    self.controls
                        .set_solo((self.controls.solo() != Some(i)).then_some(i));
                }
            }
            Hit::Arm(i) if self.armed == Some(i) => {
                let sound = self.sound();
                self.controls.bank.write().save(i, &sound);
                self.store_timbre(i + 1);
                self.bank_edited(cx);
                self.armed = None;
                self.recall(cx, FIRST + i);
            }
            Hit::Arm(i) => self.armed = Some(i),
            Hit::Cancel => self.armed = None,
            Hit::Clear => {
                if let Some(i) = self.armed {
                    if self.confirm_clear {
                        self.controls.bank.write().slots[i] = None;
                        self.controls.library.write().snapshots[i + 1] = None;
                        for s in 0..SOURCES.len() {
                            self.remove_route(cx, s, i);
                        }
                        self.bank_edited(cx);
                        self.confirm_clear = false;
                        self.armed = None;
                        self.recall(cx, BASE);
                    } else {
                        self.confirm_clear = true;
                    }
                }
            }
            Hit::Cue(cue) if cue >= FIRST => {
                let i = cue - FIRST;
                if self.controls.bank.read().slots[i].is_none() {
                    self.armed = Some(i);
                } else if self.armed.is_some() {
                    let current = self.sound();
                    let copy = self.controls.bank.read().overlay(i, &current);
                    self.copy_timbre(cue);
                    self.write_live(cx, &copy);
                } else {
                    self.recall(cx, cue);
                }
            }
            Hit::Cue(cue) => self.recall(cx, cue),
            Hit::SetBase => {
                let sound = self.sound();
                self.controls.bank.write().base = sound;
                self.store_timbre(0);
                self.controls.set_solo(None);
                self.bank_edited(cx);
                self.recall(cx, BASE);
            }
            _ => (),
        }
    }

    fn key_for(&self, over: Option<Hit>) -> Option<Value> {
        match over? {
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
            Hit::EqPoint(i) => self.selected.map(|s| Value::Depth(s, i)),
            Hit::Filter(j) => self.selected.map(|s| Value::Depth(s, FILTER_KEYS[j])),
            _ => None,
        }
    }

    fn filter(&self, cx: &mut EventContext, j: usize, x: f32, y: f32) {
        let (l, t, w, h) = filter_plot(j);
        let cut = FILTER_KEYS[j];
        let frame = self.monitor.frame.read();
        let offset = crate::filters::tracked(&frame.values, j, frame.note) - frame.values[cut];
        drop(frame);
        Value::Knob(cut).set(self, cx, ((x - l) / w - offset).clamp(0., 1.));
        Value::Knob(cut + 1).set(self, cx, (1. - (y - t) / h).clamp(0., 1.));
    }

    fn stop(&mut self, cx: &mut EventContext) {
        let Some(drag) = self.drag.take() else {
            return;
        };
        match drag {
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
                let count = self.controls.design.read().pad.count;
                if count > 1 {
                    self.controls.design.write().pad.paused = false;
                    Value::Knob(199).once(self, cx, 0.2);
                    for j in 196..198 {
                        Value::Knob(j).once(self, cx, 0.5);
                    }
                    if self.sound().knobs[202] == 0. {
                        Value::Knob(202).once(self, cx, 1.);
                    }
                }
            }
            Drag::Graph(6) => {
                for j in 196..198 {
                    Value::Knob(j).end(self, cx);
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
            Drag::Route(_) => *self.monitor.preview.write() = None,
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
        let r = row(slot);
        let nx = r.0 + 20.;
        let width = arm(slot).0 - nx - 4.;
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
            WindowEvent::MouseDoubleClick(MouseButton::Left)
                if point_in_rect(x, y, field_rect) =>
            {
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

    pub(super) fn handle(
        &mut self,
        cx: &mut EventContext,
        e: &WindowEvent,
        x: f32,
        y: f32,
    ) -> bool {
        if let Some((j, text)) = &mut self.expression {
            match *e {
                WindowEvent::MouseDown(MouseButton::Left) => {
                    if let Some(ci) = (0..FORMULA_CHIPS.len()).find(|&ci| point_in_rect(x, y, formula_chip(ci))) {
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
                            g.formula_mode = true;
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
        let over = self.hit_at(x, y);
        if self.drag.is_none() {
            self.keyboard.event(cx, e, PIANO, x, y);
        }
        if matches!(e, WindowEvent::MouseDown(..) | WindowEvent::MouseMove(..)) {
            self.hover = Some((x, y));
        }
        let fine = cx.modifiers().shift();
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
                if let Some(menu) = over.and_then(|h| self.menu_for(h, x, y)) {
                    self.menu = Some(menu);
                    return true;
                }
                if let (Some(Hit::Frame(i)), Page::Sources(osc @ 0..=2)) = (over, self.page) {
                    self.assets.frame = i;
                    self.drag = Some(Drag::Frames(self.frame_count(osc)));
                } else if let Some(Hit::Insert(slot)) = over {
                    self.drag = Some(Drag::Insert(slot, y - insert_row(slot).1));
                } else if let Some(key) = self.key_for(over) {
                    if let Some(j) = voice_osc(key) {
                        self.drag = Some(Drag::Voices(VoiceDial::new(self, j, y)));
                        cx.capture();
                        return true;
                    }
                    if let Value::Knob(i @ FX..) = key {
                        if i < GLIDE && (i - FX) % STRIDE == crate::effects::POWER {
                            key.once(self, cx, if key.value(self) > 0. { 0. } else { 1. });
                            return true;
                        }
                    }
                    if let Value::Knob(i) = key {
                        if self.page == Page::Oscillators
                            && (SHAPE..SHAPE + 9).contains(&i)
                            && !fine
                        {
                            for key in SHAPE..SHAPE + 9 {
                                Value::Knob(key).start(self, cx);
                            }
                            self.plot_edit(cx, 7, x, y);
                            self.drag = Some(Drag::Graph(7));
                            cx.capture();
                            return true;
                        }
                        let span = match self.page {
                            Page::Unison(j) => (0..5)
                                .find(|&row| {
                                    crate::unison::row_key(j, row) == i
                                        && y >= spread_row(row).1 + 28.
                                })
                                .map(|row| {
                                    let (left, _, width, _) = spread_row(row);
                                    (left + 7., width - 14.)
                                }),
                            Page::Oscillators => (0..3)
                                .find(|&j| {
                                    primary(j, self.engines()[j]).is_some_and(|(key, _)| key == i)
                                })
                                .filter(|&j| point_in_rect(x, y, osc_position(j)))
                                .map(|j| {
                                    let (left, _, width, _) = osc_position(j);
                                    (left + 3., width - 6.)
                                }),
                            Page::Sources(osc @ 0..=2)
                                if i == POSITIONS[osc] && point_in_rect(x, y, FRAME_POSITION) =>
                            {
                                Some(frame_span(self.frame_count(osc)))
                            }
                            Page::Sources(j)
                                if i == scan(j) + 1 && point_in_rect(x, y, SCAN_PLOT) =>
                            {
                                Some((SCAN_PLOT.0, SCAN_PLOT.2))
                            }
                            Page::Sources(j)
                                if self.engines()[j].player()
                                    && !(self.orbit_menu && point_in_rect(x, y, ORBIT_MENU))
                                    && point_in_rect(x, y, SAMPLE_WAVE) =>
                            {
                                Some((SAMPLE_WAVE.0, SAMPLE_WAVE.2))
                            }
                            _ => None,
                        };
                        if let Some((left, width)) = span.filter(|_| !fine) {
                            key.start(self, cx);
                            key.set(self, cx, ((x - left) / width).clamp(0., 1.));
                            self.drag = Some(Drag::Position(key, left, width));
                            cx.capture();
                            return true;
                        }
                        if let Some(pad) = pads::Pad::find(self.page, i) {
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
                    self.drag = Some(Drag::Adjust {
                        key,
                        last: (x, y),
                        n: key.value(self),
                        started: false,
                    });
                } else {
                    match over {
                        Some(Hit::EqPoint(i)) => {
                            self.drag = Some(Drag::Eq(eq::DragPoint::new(self, i, x, y)))
                        }
                        Some(Hit::GestureBar(bar_idx)) => {
                            if let Some(g_idx) = self.page_gesture() {
                                let rect = [GESTURE_BAR_0, GESTURE_BAR_1, GESTURE_BAR_2][bar_idx];
                                let val = ((x - rect.0) / rect.2).clamp(0., 1.);
                                {
                                    let mut d = self.controls.design.write();
                                    let spec = &mut d.gestures[g_idx].spec;
                                    match bar_idx {
                                        0 => spec.curve = val,
                                        1 => spec.key_tilt = val,
                                        _ => spec.slide_mod = val,
                                    }
                                }
                                self.bank_edited(cx);
                                self.drag = Some(Drag::GestureBar(g_idx, bar_idx));
                            }
                        }
                        Some(Hit::Speed(j)) => {
                            if self.controls.view_design().curves.shapes[j - 2].division != 0 {
                                return true;
                            }
                            self.drag = Some(Drag::Speed(
                                j,
                                x,
                                self.controls.view_design().curves.rates[j - 2],
                            ))
                        }
                        Some(Hit::MotionGraph | Hit::OrbitPad) => {
                            let action = match over {
                                Some(Hit::MotionGraph) => 8,
                                _ if self.record_path => {
                                    self.controls.design.write().pad.count = 0;
                                    9
                                }
                                _ if fine => self.near_node(x, y).unwrap_or_else(|| {
                                    let pad = self.controls.design.read().pad;
                                    pad.path
                                        .iter()
                                        .take(pad.count as usize)
                                        .enumerate()
                                        .min_by_key(|(_, v)| {
                                            let (a, b) = screen(**v);
                                            (x - a).hypot(y - b) as u32
                                        })
                                        .map_or(10, |(i, _)| 11 + i)
                                }),
                                _ => {
                                    for j in 196..198 {
                                        Value::Knob(j).start(self, cx);
                                    }
                                    6
                                }
                            };
                            self.drag = Some(Drag::Graph(action));
                            self.plot_edit(cx, action, x, y);
                        }
                        Some(Hit::Pencil) => {
                            if let Page::Sources(osc) = self.page {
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
                        Some(Hit::Offset(osc, row, voice)) => {
                            self.drag = Some(Drag::Offset {
                                osc,
                                row,
                                voice,
                                last: y,
                                changed: false,
                            })
                        }
                        Some(Hit::Source(s)) => self.drag = Some(Drag::Route(s)),
                        Some(Hit::EnvPoint(start, node)) => {
                            let p = self.sound();
                            self.drag = Some(Drag::EnvPoint {
                                start,
                                node,
                                at: (x, y),
                                initial: std::array::from_fn(|i| p.knobs[start + i]),
                                changed: [false; 4],
                            });
                        }
                        Some(Hit::Envelope) => self.drag = Some(Drag::Route(2)),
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
                        None => self.selected = None,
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
                    self.browser.refresh();
                } else if let Some(Hit::Preset(i)) = over {
                    self.browser.tag_target = self
                        .browser
                        .entries
                        .get(self.browser.first + i)
                        .map(|e| e.name.clone());
                } else if let Some(Hit::TimingValue(k, field)) = over {
                    self.set_timing(cx, k, field, 0);
                } else if let Some(Hit::Via(k)) = over {
                    self.set_via(cx, k, None);
                } else if let Some(Hit::Curve(j)) = over {
                    self.curve_down(cx, j, x, y, true);
                } else if over == Some(Hit::OrbitPad) {
                    if let Some(i) = self.near_node(x, y) {
                        let mut d = self.controls.design.write();
                        d.pad.disabled[i] = !d.pad.disabled[i];
                        drop(d);
                        self.bank_edited(cx);
                    }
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
            WindowEvent::MouseMove(..) => match self.drag {
                Some(Drag::Offset {
                    osc,
                    row,
                    voice,
                    last,
                    changed,
                }) => {
                    let mut offsets = self.controls.edit_offsets();
                    let prev = offsets.coefficient(osc, row, voice);
                    let scale = if row % 5 == 2 { 38. } else { 19. };
                    offsets.set(
                        osc,
                        row,
                        voice,
                        prev + (last - y) / scale * if fine { 0.1 } else { 1. },
                    );
                    self.drag = Some(Drag::Offset {
                        osc,
                        row,
                        voice,
                        last: y,
                        changed: changed || prev != offsets.coefficient(osc, row, voice),
                    });
                }
                Some(Drag::EnvPoint {
                    start,
                    node,
                    at,
                    initial,
                    mut changed,
                }) => {
                    let r = if self.page == Page::Paths {
                        ENV_PLOT
                    } else {
                        AUX_PLOT
                    };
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
                    let delta = (dial.y - y) / if fine { 48. } else { 10. };
                    dial.y = y;
                    dial.step(self, cx, delta);
                    self.drag = Some(Drag::Voices(dial));
                }
                Some(Drag::Field(key, field)) => key.set(self, cx, field.value(x)),
                Some(Drag::Position(key, left, width)) => {
                    key.set(self, cx, ((x - left) / width).clamp(0., 1.))
                }
                Some(Drag::Graph(action)) => self.plot_edit(cx, action, x, y),
                Some(Drag::Adjust {
                    key,
                    last,
                    n,
                    started,
                }) => {
                    let (dx, dy) = (x - last.0, last.1 - y);
                    let delta = if dx.abs() > dy.abs() { dx } else { dy };
                    if delta != 0. {
                        if !started {
                            key.start(self, cx);
                        }
                        let n = (n + delta * if fine { 0.00055 } else { 0.0055 }).clamp(0., 1.);
                        let value = if !fine && matches!(key, Value::Knob(1 | 6 | 43)) {
                            (n * 48.).round() / 48.
                        } else if !fine
                            && matches!(key, Value::Knob(i) if FILTER_MODELS.contains(&i))
                            && (3. * n - (3. * n).round()).abs() < 0.035
                        {
                            (3. * n).round() / 3.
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
                    }
                }
                Some(Drag::GestureBar(g_idx, bar_idx)) => {
                    let rect = [GESTURE_BAR_0, GESTURE_BAR_1, GESTURE_BAR_2][bar_idx];
                    let val = ((x - rect.0) / rect.2).clamp(0., 1.);
                    {
                        let mut d = self.controls.design.write();
                        let spec = &mut d.gestures[g_idx].spec;
                        match bar_idx {
                            0 => spec.curve = val,
                            1 => spec.key_tilt = val,
                            _ => spec.slide_mod = val,
                        }
                    }
                    self.bank_edited(cx);
                }
                Some(Drag::Speed(j, start, v)) => {
                    self.controls.edit_curves().rates[j - 2] = (v
                        + (if j >= 4 { -1. } else { 1. }) * (x - start) / speed_bar(j).2)
                        .clamp(0., 1.);
                    self.bank_edited(cx);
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
                if let Some(Drag::Insert(from, _)) = self.drag {
                    if let Some(to) = insert_slot(x, y).filter(|&to| to != from) {
                        self.controls.edit_order().move_to(from, to);
                        self.bank_edited(cx);
                    }
                }
                if let Some(Drag::Draw(osc, _)) = self.drag {
                    self.assets.spectrum = None;
                    if let Some(drawing) = self.assets.drawing.take() {
                        self.assets.error = self.publish_table(osc, drawing).err();
                        self.bank_edited(cx);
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
                                    let depth = depth.unwrap_or_else(|| {
                                        scene_drop(self.controls.morph[i].amount.value())
                                    });
                                    Value::SceneDepth(s, i).once(self, cx, 0.5 + depth * 0.5);
                                }
                            }
                        }
                        self.select_source(s);
                    } else if over == Some(Hit::Source(s)) || over == Some(Hit::Envelope) && s == 2
                    {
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
            WindowEvent::MouseDoubleClick(MouseButton::Left) => {
                self.stop(cx);
                if let Some(Hit::Cue(cue)) =
                    over.filter(|h| matches!(h, Hit::Cue(c) if *c >= FIRST))
                {
                    if let Some(scene) = &self.controls.bank.read().slots[cue - FIRST] {
                        cx.focus();
                        self.rename = Some(SceneRename::new(cue - FIRST, scene.name.clone()));
                        return true;
                    }
                }
                if let Some(Hit::Offset(j, row, v)) = over {
                    self.controls
                        .edit_offsets()
                        .set(j, row, v, crate::unison::baseline(row, v));
                    self.bank_edited(cx);
                    return true;
                }
                if let Some(k) = self.key_for(over).or({
                    if let Some(Hit::EqPoint(i)) = over {
                        Some(Value::Knob(i))
                    } else {
                        None
                    }
                }) {
                    if let Some(j) = voice_osc(k) {
                        let mut dial = VoiceDial::new(self, j, y);
                        let defaults = dial
                            .keys()
                            .map(|v| v.param(&self.controls).default_normalized_value());
                        dial.write(self, cx, defaults);
                        dial.finish(self, cx);
                        return true;
                    }
                    if let Value::Knob(key) = k {
                        if let Some(pad) = pads::Pad::find(self.page, key) {
                            for key in pad.keys {
                                let v = Value::Knob(key);
                                v.once(
                                    self,
                                    cx,
                                    v.param(&self.controls).default_normalized_value(),
                                );
                            }
                            return true;
                        }
                    }
                    k.once(
                        self,
                        cx,
                        if matches!(k, Value::Depth(..) | Value::SceneDepth(..)) {
                            0.5
                        } else {
                            k.param(&self.controls).default_normalized_value()
                        },
                    );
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
                if let Some(Hit::Offset(j, row, v)) = over {
                    let mut offsets = self.controls.edit_offsets();
                    let n = offsets.coefficient(j, row, v);
                    offsets.set(j, row, v, n + dy * if fine { 0.005 } else { 0.05 });
                    drop(offsets);
                    self.bank_edited(cx);
                    return true;
                }
                if let (Some(Hit::Frame(_)), Page::Sources(osc @ 0..=2)) = (over, self.page) {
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
                    if let Some(Hit::EqPoint(i)) = over {
                        Some(Value::Knob(if i == eq::BELL { i + 1 } else { i }))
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
                let delta = if fine {
                    0.001
                } else if matches!(k, Value::Knob(416 | 419 | 422 | 425 | 428 | 431)) {
                    1. / 24.
                } else if matches!(k, Value::Knob(1 | 6 | 43)) {
                    1. / 48.
                } else {
                    0.01
                };
                k.once(self, cx, (k.value(self) + dy * delta).clamp(0., 1.));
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
                } else if self.page == Page::Effects && self.eq_expanded && self.selected.is_none()
                {
                    self.set_eq_expanded(false);
                } else if matches!(self.page, Page::Sources(0..=2))
                    && self.selected.is_none()
                    && self.armed.is_none()
                    && self.controls.solo().is_none()
                {
                    self.open_page(Page::Oscillators);
                } else if self.selected.take().is_none() {
                    self.confirm_clear = false;
                    self.armed = None;
                    self.controls.set_solo(None);
                }
            }
            _ => return false,
        }
        true
    }

    pub(super) fn tooltip(&self) -> String {
        let Some(hit) = self.hover.and_then(|(x, y)| self.raw_hit_at(x, y)) else {
            if self.inspector.open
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
                return "Cancel recording without drawing a new path.".into();
            }
            let mix = if self.sound().knobs[202] == 0. {
                ", and raises Pad mix to 100%"
            } else {
                ""
            };
            return format!(
                "Record one stroke. Releasing starts Loop playback, centres X and Y{mix}."
            );
        }
        if let Some(i) = destination(Some(hit)) {
            let pad = core_axis_filter(i);
            let corner = (0..FILTERS).find(|&j| core_corners(j).contains(&i));
            if let Some(j) = pad.or(corner) {
                let p = self.sound();
                let source = match hit {
                    Hit::Value(Value::Depth(s, _)) => Some(s),
                    _ => self.source(),
                };
                if p.idle_blend(j).is_some() {
                    if let Some(s) = source {
                        if pad.is_some() && p.depth[s][i].abs() < 1e-5 {
                            return "Assigning a nonzero depth to this axis also raises Blend to 100%. Undo restores both.".into();
                        }
                    } else if pad.is_some() {
                        return "Drag to blend the four cores. This will raise Blend to 100%."
                            .into();
                    } else {
                        return "Choose a filter core for this corner. This will raise Blend to 100%.".into();
                    }
                }
            }
        }
        let text = self.control_help();
        if let ControlState::Quiet(reason) = state {
            return format!("{text}  {reason}");
        }
        text
    }
    fn control_help(&self) -> String {
        if self.response.is_some() {
            return "Drag across the graph to draw a response. Each stroke is one undo step. Done or Escape closes the editor.".into();
        }
        if self.menu.is_some() {
            return "Choose an option or use the arrow keys and Enter. Escape cancels.".into();
        }
        if self.assets.mode != TableTool::Wave && matches!(self.hovered(), Some(Hit::Pencil)) {
            if let (Page::Sources(osc), Some((x, y))) = (self.page, self.hover) {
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
        if matches!(self.drag, Some(Drag::Insert(..))) {
            return "Release on a row to move this effect. Escape or release outside the rack to cancel.".into();
        }
        if self.browser.naming.is_some() {
            return "Type a name and press Enter to save or overwrite. Escape cancels.".into();
        }
        if self.browser.searching {
            return "Type to filter presets by name or tag. Enter or Escape closes search.".into();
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
                        (format!("Morph {}", SLOTS[i]), self.route(s, i).depth)
                    }
                };
                return format!("{} → {name}    {:+.1}%    Scroll to adjust depth. Shift for fine changes. Drop to apply or move away to cancel.", SOURCES[s],depth*100.);
            }
            return format!(
                "Drag {} onto a control. Scroll to adjust the depth before dropping.",
                SOURCES[s]
            );
        }
        let h = match self.drag {
            Some(Drag::Offset {
                osc, row, voice, ..
            }) => Some(Hit::Offset(osc, row, voice)),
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
        if let Some(Hit::Cue(c)) = h {
            if c >= FIRST {
                if let Some(scene) = &self.controls.bank.read().slots[c - FIRST] {
                    if self.armed.is_some() {
                        return format!("{}   ·   Copy this scene’s moves into Live, keeping your other edits. Double-click to rename.", scene.name);
                    }
                    let n = scene.edits.count();
                    return format!("{}   ·   {n} {}   ·   Click to cue and reset morphs. Double-click to rename.",scene.name,if n==1 {"move"} else {"moves"});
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
            let hint = if matches!(self.page, Page::Motion(_))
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
                    return format!("Macro {}  ·  {speed}    Drag horizontally to change generator speed. Drag the name to assign its output.",i+1);
                }
            }
            return format!("Macro {}   ·   {:.1}%   ·   Drag horizontally to set its value. Drag its name to assign it.",i+1,self.controls.macros[i].amount.value()*100.);
        }
        if let Some(Value::SceneDepth(s, i)) = target {
            let r = self.route(s, i);
            return format!("{} to Morph {}    {:+.1}%    {}    {}    Drag for depth. Right-click removes the route. Tab toggles depth editing.",
                SOURCES[s],SLOTS[i],r.depth*100.,if r.per_note {"Per note"} else {"Global"},if r.bipolar {"Bipolar"} else {"Unipolar"});
        }
        if let Some(Value::Depth(s, i)) = target {
            let depth = self.sound().depth[s][i] * 100.;
            return format!("{} to {}   {depth:+.1}%     Drag right or up to increase depth. Right-click to remove. Tab toggles depth editing.",SOURCES[s],self.destination_name(i));
        }
        if let Some(Value::Knob(i)) = target {
            if voice_osc(Value::Knob(i)).is_some() {
                return if self.controls.design.read().eco {
                    "Voices    Drag or scroll to set 1–4 voices in Eco. Additional lanes stay saved until you turn Eco off."
                } else {
                    "Voices    Drag or scroll to set 1–16 voices. Double-click for one voice. Larger stacks use more CPU."
                }.into();
            }
            if let Some(pad) = pads::Pad::find(self.page, i) {
                let sound = self.sound();
                let [a, b] = pad.keys.map(|key| sound.knobs[key]);
                if i == BLEND_X {
                    let [g1, g2, g3] = crate::filters::Chain::new(&sound.knobs).output_gains();
                    return format!("F1 {:.0}%   F2 {:.0}%   F3 {:.0}%    Output levels after links. Drag to blend. Double-click to centre. Drop a source on X or Y.",100.*g1,100.*g2,100.*g3);
                }
                if core_axis_filter(i).is_some() {
                    return format!("X {:.0}%   Y {:.0}%    Drag to blend the four cores. Drop a source on X or Y. Double-click resets the pad.",100.*a,100.*b);
                }
                let [a, b, c] = crate::waves::shape_weights(a, b);
                return format!("Soft {:.1}%   Clip {:.1}%   Fold {:.1}%    Drag to blend. Drop a source on X or Y. Double-click resets both axes.",a*100.,b*100.,c*100.);
            }
            if i == 200 && self.free_orbit() {
                return "Orbit speed in Hz. Drag horizontally for continuous playback speed, independent of host tempo.".into();
            }
            if let Some(j) = POSITIONS.iter().position(|&p| p == i) {
                match self.controls.library.read().engines[j] {
                    Kind::Pulse=>return "Pulse width. Sweep the high portion of the cycle from 10% to 90%.".into(),
                    Kind::Fm=>return "FM index. Raise the depth of the internal frequency modulation to add harmonics.".into(),
                    _=>()
                }
            }
            if (SHAPE..SHAPE + 9).contains(&i) {
                let uses = availability::curve_users(&self.sound().knobs);
                return format!("Draw the transfer curve. Shift-drag a single knot. {uses}");
            }
            if i == CHAIN_ORDER {
                return "Choose the order of the three filters.".into();
            }
            if (175..=177).contains(&i) {
                return "Choose the oscillator driving this row’s FM, ring and sync. Self feeds this oscillator back into itself.".into();
            }
            if (170..=173).contains(&i) {
                let k = self.sound().knobs;
                let paths = (0..FILTERS)
                    .filter(|&j| availability::feedback(&k, j))
                    .map(|j| ["F1", "F2", "F3"][j])
                    .collect::<Vec<_>>();
                let status = if paths.is_empty() {
                    "No active returns.".to_owned()
                } else {
                    format!("Used by {}.", paths.join(", "))
                };
                let help = match i {
                    170 => "Crossfeed blends in the preceding filter’s delay tap in chain order. The last feeds the first.",
                    171 => "Loop drive shapes the feedback before it returns to each filter.",
                    172 => "Select the feedback shaper. Drawn uses the shared transfer curve.",
                    _ => "Loop HP removes low frequencies from the feedback.",
                };
                return format!("{help} {status}");
            }
            if crate::studio::choices(i).is_some() {
                return format!(
                    "{}    Choose a value or drop a source to modulate it.",
                    self.destination_name(i)
                );
            }
            let help = match i {
                SHAPE..=288 => "Draw across the curve. Shift-drag a single knot for fine control. Drop a source on a knot to modulate it.",
                178..=180 => "Fold the oscillator before the filter sends. Drag right or up for more folding.",
                181 => "Fold the combined signal after the filters and resonator.",
                _ if engine_control(i).is_some()=>crate::studio::help(i),
                268 | 270 => "Drag to widen the crossfade around the split. Shift-drag vertically for fine changes.",
                POS_A | POS_B | POS_C if self.page == Page::Oscillators => "Drag the waveform to scan Position, or click its track. Click the table name to edit frames, harmonics or import a WAV.",
                POS_A | POS_B | POS_C if matches!(self.page,Page::Sources(_)) => "Drag the track under the frames to set Position. Shift-drag for fine control. Drop a modulator here to vary the sounding frame.",
                POS_A | POS_B | POS_C => {
                    "Scan the wavetable by dragging across the waveform or changing Position."
                }
                1 | 6 |43 => "Drag or scroll to tune in semitones. Hold Shift for finer pitch changes.",
                2 | 7 |44 => "Drag horizontally or vertically to detune by up to 50 cents in either direction. Double-click to reset.",
                3 | 8 |45|272 => "Point left or right to position the sound. The middle snaps to centre. Shift-drag vertically for fine changes.",
                169=>"Spread the first input left and the last input right. The middle filter keeps its stereo input.",
                216|372|397|278=>"Pull the circles apart for more stereo width. Drag toward the centre to narrow the field.",
                4 | 9 |46 => "Set the level after the oscillator shaper and before the mix shaper.",
                50|55|60=>"Offset stacked pitches symmetrically by up to 50 cents.",
                51|56|61=>"Pull the circles apart to spread the unison voices. Use two or more voices to hear the difference.",
                52|57|62=>"Stretch the upper harmonics while keeping the fundamental in tune.",
                53|58|63=>"Bend the oscillator phase to reshape each cycle.",
                SEND..=89 | SEND3..CHAIN_ORDER => "Drag horizontally to send this source to the filter. Turn all three sends down to silence the source.",
                MODE | MODE2 | MODE3 => "Sweep low-pass to band-pass to high-pass. In Notch, blend toward all-pass. In Bell, sweep from boost to cut.",
                TRACK | 74 | TRACK3 => "At 100% the cutoff follows pitch by one octave per octave, centered on MIDI note 60.",
                MODEL | 76 | MODEL3 => "Drag horizontally to blend between 12 dB, 24 dB, notch and bell responses. Shift bypasses snapping.",
                CUTOFF | RES | CUT2 | RES2 | CUT3 | RES3 => "Drag this value horizontally or move the graph handle for cutoff and resonance together.",
                WET | 78 | WET3 => "Blend the dry input with the filtered and shaped signal.",
                SERIES | PATHS => "Divert this share of the first named filter into the next one. Set both links to zero for parallel or both to 100% for a full chain.",
                155 | 162 | 349 => "Blend from the response above to the four cores in the pad. Drag the pad to set their proportions.",
                156 | 163 | 350 => "Drive the filter input using the adjacent Shape setting.",
                158 | 165 | 352 => "Feed the delayed output back into the filter. Crossfeed blends in another filter’s delay tap.",
                159 | 166 | 353 => "Roll off high frequencies in the feedback loop.",
                160 | 167 | 354 => "Add delay to the cutoff-tuned feedback path. Comb cores also use this delay.",
                MIX => "Drag the graph to shape each direct input bus before filtering. Zero bypasses the stage.",
                AMP => "Drag the graph to shape the voice after its amp envelope. Zero bypasses the stage.",
                DRIVE_A | DRIVE_B | DRIVE_C | FILTER | DRIVE2 | DRIVE3 => "Drag the graph to change output drive. Blend Soft, Clip and Fold on the triangle. Zero bypasses this stage.",
                TONE.. =>crate::studio::help(i), AUDIO.. =>"Turn up to run this LFO shape at audio rate on FM, Ring, Sync, spectral warp, phase warp and oscillator drive. Zero restores normal routing.",
                CROSS.. =>match (i-CROSS)%4{
                    0=>"Bend the carrier frequency through zero using the other oscillator, taken before its level control.",
                    1=>"Blend into the product of both waveforms. The modulator can be silent in the mix.",
                    2=>"Blend toward hard sync. The other oscillator restarts this wave on every cycle. Raise the carrier pitch to hear more harmonics.",
                    _=>"Add up to twelve voices to the original unison stack. Detune and Spread apply to the whole stack.",
                },
                GLIDE=>"Set glide between overlapping notes from zero to two seconds. Drag horizontally or drop a source here.",
                FX.. if (i-FX)%STRIDE==crate::effects::POWER=>"Click to toggle this effect. Power can also be morphed or modulated without changing Mix.",
                FX.. if (i-FX)%STRIDE==5=>"Drag horizontally to blend this effect with its input. Power and Mix are both stored in scenes.",
                111=>"Set delay time from 10 ms to two seconds. Changes bend the pitch of the echoes.",
                113=>"Feed repeats across the stereo field. At 100% each repeat switches sides.",
                119=>"Adjust the time for the reverb to decay by 60 dB.",
                125..=130 if self.page==Page::Effects && self.eq_expanded=>"Drag horizontally or scroll to adjust. Drag the bell in the graph to edit frequency and gain together.",
                125|129=>"Adjust the low shelf at 140 Hz or high shelf at 5.7 kHz.",
                FX.. =>"Drag horizontally to adjust. Shift for fine changes. The newest voice drives modulation of this stereo effect.",
                ATTACK => "Set the time from a note strike to peak level.",
                DECAY => "Set how quickly the envelope falls from its peak to the sustain level.",
                SUSTAIN => "Set the level held until the key or sustain pedal is released.",
                RELEASE => "Set how long the sound lingers after release.",
                RATE_1 | RATE_2 => "Set the free LFO speed in Hz. Tempo divisions override this rate.",
                32..=39=>"Adjust this modulation envelope independently of the amp envelope. Its timing and sustain are stored in scenes.",
                40|41=>"Set the rate of new random values. Hold jumps between them and Smooth interpolates.",
                18 | 20 => "Morph from sine through triangle and saw to pulse in Classic mode. Custom mode uses the drawn curve.",
                OUT => {
                    "Adjust final voice gain before the stereo safety limiter. Drag horizontally."
                }
                _ if i % 2 == 1 => "Drive this shaper harder. Zero bypasses the stage.",
                _ => "Blend between soft saturation, hard clipping and wavefolding.",
            };
            if self.page == Page::Filters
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
            Some(Hit::Cue(LIVE)) => "Return to your working sound and zero the morph knobs.",
            Some(Hit::Cue(BASE)) => "Recall the reference sound and zero the morph knobs. Live keeps your previous edits.",
            Some(Hit::Cue(_)) => "Click to cue this scene. Double-click to rename.",
            Some(Hit::SetBase) => "Make this sound the new Base. Saved scenes inherit it wherever they have no stored move.",
            Some(Hit::Solo(i)) if self.controls.solo()==Some(i)=>"Exit Solo and restore the cue and all scene movement. Your scene edits stay saved.",
            Some(Hit::Solo(_))=>"Edit this scene directly with incoming morphs paused. Sound modulation keeps playing. Undo reverses edits.",
            Some(Hit::Cancel) if self.controls.solo().is_some()=>"Return to the previous mix. Solo edits are already saved to the scene.",
            Some(Hit::Cancel) => "Disarm without writing the scene. Keep the current sound.",
            Some(Hit::Clear) => "Click twice to erase this slot and return to Base.",
            Some(Hit::Arm(i)) if self.armed == Some(i) => "Save differences from Base, including routing depths, into the armed slot.",
            Some(Hit::Arm(_)) => "Arm this slot, edit the sound or recall moves, then press Save to store differences from Base. Cancel keeps Live edits.",
            Some(Hit::Value(Value::Morph(_))) if self.controls.solo().is_some()=>"Morph paused in Solo. Exit Solo to hear all scene routes.",
            Some(Hit::Value(Value::Morph(_))) => "Drag to blend from the current cue or drop a source here. Set scope and polarity in Routes → Matrix → Scene morphs.",
            Some(Hit::Value(Value::Fade)) => "Drag horizontally to set the duration of each cue transition, from instant to four seconds.",
            Some(Hit::GroupMenu)=>"Choose a group of sound destinations.",
            Some(Hit::Envelope) => "Drag to a knob or scene to audition. Click the source or press Tab to toggle depth editing.",
            Some(Hit::EnvPoint(_,node))=>["Drag the peak left or right to set attack time.","Drag horizontally for decay and vertically for sustain.","Drag left for a longer release, right for a shorter one."][node],
            Some(Hit::Filter(_)) => "Drag the graph horizontally for cutoff and vertically for resonance.",
            Some(Hit::Piano) => pleasant_ui::playable_keyboard::HELP,
            Some(Hit::InspectorTiming)=>"Switch between route depth and smoothing or quantization.",
            Some(Hit::Rail(true))=>"Show Parameter Inspector for the last control. Drag a source over this tab to assign it here.",
            Some(Hit::Rail(false))=>"Show the modulators. Drag a source to a control or scene, or press Tab to edit depths.",
            Some(Hit::Pin)=>"Pin this parameter while you move across other controls. Click again to follow the pointer.",
            Some(Hit::InspectAxis(_))=>"Inspect this pad axis and its incoming routes. Drop a source here to connect it.",
            Some(Hit::InspectScene(_))=>"Inspect the modulation feeding this scene without recalling it.",
            Some(Hit::Eco)=>"Eco limits unison to 4 voices per stack, 4 overlapping grains and 12 Body modes. Turn it off to hear the saved values.",
            Some(Hit::EqToggle) if self.eq_expanded=>"Collapse the EQ and return to the rack. Escape also closes the graph.",
            Some(Hit::EqToggle)=>"Expand the EQ in the rack. Drag the graph handles to shape the sound.",
            Some(Hit::VocToggle) if self.vocoder_expanded=>"Collapse the Vocoder and return to the rack.",
            Some(Hit::VocToggle)=>"Expand the 24-band stereo Vocoder spectrum and routing view.",
            Some(Hit::OscInputBus(_))=>"Switch which stereo input bus (Main Ch 1/2 or Aux Ch 3/4) feeds this live oscillator.",
            Some(Hit::CaptureLive(_, false))=>"Copy the recent 2 s live input ring buffer into this oscillator's Sample slot.",
            Some(Hit::CaptureLive(_, true))=>"Extract cycles from the recent live input ring buffer into a custom wavetable.",
            Some(Hit::InputAction(_))=>"Configure dual stereo audio input routing, analysis, thru, and insert modes.",
            Some(Hit::RackSlot(slot))=> {
                let unit = self.controls.view_design().order.ids()[slot];
                return format!("Open {} in the rack. The signal flows through these inserts from left to right.",crate::effects::TITLES[unit])
            },
            Some(Hit::Page(Page::Unison(_)))=>"Edit the oscillator stack, sub and upper voices, drift and polyphonic variation.",
            Some(Hit::Offset(j,row,v))=>{
                let coeff=self.controls.view_design().offsets.coefficient(j,row,v);
                return format!("{} {} {:02}    {:+.1}% of spread    Drag vertically or scroll. Double-click to restore. {}", SPREAD_LABELS[row%5],if row>=5 {"lane"}else{"voice"},v+1,coeff*100.,if matches!(row,3|4) {"Shared by A, B and C."}else{"Dots on active lanes show blended offsets."});
            }
            Some(Hit::Page(Page::Filters))=>"Open Filters to edit all three responses, core blends, input sends and feedback.",
            Some(Hit::Page(Page::Paths)) if self.page == Page::Filters && self.hover.is_some_and(|(x,y)| point_in_rect(x,y,FILTER_RATES)) => "Open the shared audio-rate controls for LFO 1 and LFO 2 in Paths.",
            Some(Hit::Page(Page::Paths))=>"Open Paths for oscillator routing, folding, audio-rate LFO speeds and the amp envelope.",
            Some(Hit::EqPoint(_))=>"Drag vertically for gain. Move the bell horizontally for frequency and scroll over it for Q. Double-click resets gain.",
            Some(Hit::Theme) => "Cycle dark, light and system appearance.",
            Some(Hit::FinishRouting) if self.selected.is_some() => "Click or press Tab to return to control values. Tab again resumes depth editing.",
            Some(Hit::Engine(_))=>"Choose this oscillator’s engine across all scenes. Sample and Granular share a WAV. Selecting them sets Cloud to 0% and 100% respectively.",
            Some(Hit::Page(Page::Body))=>"Edit the resonances on the combined filter output before the amplifier.",
            Some(Hit::Page(Page::Sources(_)))=>"Open the selected oscillator’s full engine editor.",
            Some(Hit::Oscillator(_))=>"Highlight this oscillator in the side-by-side overview.",
            Some(Hit::Import)=>"Import a mono or stereo WAV of up to 1,200,000 frames. The project embeds the sound.",
            Some(Hit::Generator(4))=>"Edit a formula, e.g. tri(3*t+x*d)*v. Enter selects Formula mode. An empty expression restores the default.",
            Some(Hit::Generator(_))=>"Choose a mode, then draw. Its macro slider controls speed. Formula uses Macro 1 and 2 for phase modulation.",
            Some(Hit::MotionGraph)=>"Draw the 16 segments. Gated holds at segment 12 until release. Drag the macro label onto a knob or scene.",
            Some(Hit::Capture)=>"Include WAVs, tables, curves, voice offsets and effect order when saving scenes. Engine selection stays shared.",
            Some(Hit::FilterFm) =>"Enable audio-rate LFO 1 and 2 routes to cutoff, resonance, type, drive, return, delay and core blend. Set speeds on Paths.",
            Some(Hit::OrbitPad)=>"Raise Pad mix and drag to morph. Shift-drag a node or path point to move it. Right-click to exclude. Record a stroke then choose Playback.",
            Some(Hit::InspectBack)=>"Return to the previous parameter and its input list.",
            Some(Hit::EditSource(_))=>"Open this source’s editor. Drag the source name to assign it.",
            Some(Hit::Reveal(_))=>"Show the destination without changing its value or the current cue.",
            Some(Hit::OrbitButton(1)) if crate::studio::pick(self.sound().knobs[199],6)==0=>"Play the recorded path in Loop mode. Raise Pad mix to hear it.",
            Some(Hit::OrbitButton(1)) if self.controls.design.read().pad.paused=>"Resume the path from the paused position. Raise Pad mix to hear it.",
            Some(Hit::OrbitButton(1))=>"Pause the recorded path at its current position.",
            Some(Hit::OrbitButton(2))=>"Orbit playback, speed, influence, jitter, note offset, scene radii and reset.",
            Some(Hit::OrbitButton(3))=>"Reset scene positions, exclusions and the recorded path. The mix and playback settings stay saved.",
            Some(Hit::Period)=>"Choose the number of samples in each wavetable cycle before import. One cycle uses the entire file.",
            Some(Hit::Restore) if matches!(self.page,Page::Sources(j) if self.engines()[j].file())=>"Clear this oscillator’s WAV. Sample, Granular and Resynthesis share the file.",
            Some(Hit::Restore)=>"Replace this oscillator’s edited frames with its factory wavetable.",
            Some(Hit::DuplicateFrame)=>"Insert a copy immediately after the selected frame, up to 60 frames.",
            Some(Hit::DeleteFrame)=>"Remove the selected frame. Undo restores it.",
            Some(Hit::OscRate(_))=>"Choose this oscillator’s processing rate. Higher rates reduce aliasing and use more CPU.",
            Some(Hit::Frame(_))=>"Click, drag or scroll to select a frame to draw. The position marker follows the sounding blend.",
            Some(Hit::Wavetable(tool))=>tool.help(),
            Some(Hit::Pencil) if self.assets.mode==TableTool::Levels=>"Draw harmonic levels from silence to full. Release to apply, or press Escape to cancel.",
            Some(Hit::Pencil) if self.assets.mode==TableTool::Phase=>"Draw phase for audible harmonics from −180° to +180°. The center line is zero.",
            Some(Hit::Pencil)=>"Draw a waveform for the selected frame. Release to rebuild the table, or press Escape to discard the stroke.",
            Some(Hit::Insert(_))=>"Drag to reorder effects. With Capture timbre on, Solo edits the selected scene’s order.",
            Some(Hit::History(false))=>"Undo the last editor change, including a preset load. Each drag is one step.",
            Some(Hit::History(true))=>"Redo a change undone in this editor session.",
            Some(Hit::Page(Page::Settings))=>"Set voicing, glide, tuning, MIDI assignments and expression.",
            Some(Hit::Page(Page::Library)) if self.page==Page::Library=>"Close presets and return to the previous page.",
            Some(Hit::Page(Page::Library))=>"Browse, tag, filter, import or overwrite presets.",
            Some(Hit::Mode(_))=>"Poly plays chords. Mono retriggers envelopes. Legato keeps them running while keys overlap.",
            Some(Hit::Takeover)=>"Follow tracks the member throughout. Hold on reuse freezes older notes when a new one starts. Hold on release also freezes on key-up. Master expression stays live.",
            Some(Hit::Zone)=>"Choose MPE off, lower zone (master channel 1) and upper zone (master channel 16).",
            Some(Hit::Range)=>"Set the member-channel pitch bend range in semitones. The master channel bends two semitones.",
            Some(Hit::Scale(true))=>"Load a Scala .scl scale anchored at A4 (440 Hz). The tuning is saved with the preset.",
            Some(Hit::Scale(false))=>"Return to twelve-tone equal temperament.",
            Some(Hit::Fav(_))=>"Toggle favourite for this preset. Saved in the local preset index.",
            Some(Hit::FilterTag(_))=>"Toggle this tag filter chip. Right-click to solo this tag.",
            Some(Hit::FilterFav)=>"Show only favourited presets.",
            Some(Hit::FilterAll)=>"Clear all active tag and favourite filters.",
            Some(Hit::FilterMode)=>"Switch tag matching between Any (OR) and All (AND).",
            Some(Hit::PresetTag(_))=>"Toggle this tag on the targeted preset. Right-click a preset row to target it without loading.",
            Some(Hit::LoadPart(_))=>"Include or exclude this section when loading a preset. Right-click to solo this section.",
            Some(Hit::LoadAll)=>"Toggle all load-part chips on or off.",
            Some(Hit::Search)=>"Search presets by name or tag.",
            Some(Hit::ClearSearch)=>"Clear the search query.",
            Some(Hit::SaveDirect)=>"Save and overwrite the current preset in Music/Tableau/Presets.",
            Some(Hit::ImportPreset)=>"Import a .tableau preset file into Music/Tableau/Presets and load the enabled parts.",
            Some(Hit::LibraryOption(option))=>match option{
                LibraryControl::Target=>"Choose a macro or scene for MIDI learn.",
                LibraryControl::Learn=>"Arm, then move the MIDI controller you want to assign. Click again to cancel.",
                LibraryControl::Clear=>"Clear the selected MIDI assignment.",
            },
            Some(Hit::Save)=>"Save as a new or overwritten preset in Music/Tableau/Presets. Type a name and press Enter.",
            Some(Hit::Preset(_))=>{
                let mask = self.browser.load_parts;
                return if mask == LOAD_ALL {
                    "Load full patch from this preset. Right-click to edit its tags without loading. Undo restores the previous sound.".into()
                } else if mask == 0 {
                    "Enable at least one load-part chip before clicking a preset.".into()
                } else {
                    format!(
                        "Load {} of {} parts from this preset. Right-click to edit its tags. Undo restores the previous sound.",
                        mask.count_ones(),
                        LOAD_PARTS.len()
                    )
                };
            }
            Some(Hit::Refresh)=>"Refresh the preset list and index from Music/Tableau/Presets.",
            Some(Hit::Page(Page::Effects))=>"Edit the stereo effects chain. Drag an effect by its name to change the processing order.",

            Some(Hit::Page(Page::Oscillators)) => "Show all three oscillators, their output shapers and the shared transfer curve.",
            Some(Hit::RouteOption(OptionKey::Scope)) => "Global moves the chord together. Per note follows each voice’s own modulation.",
            Some(Hit::RouteOption(OptionKey::Polarity)) => "Unipolar moves from the knob position in one direction. Bipolar moves to either side of it.",
            Some(Hit::RouteOption(OptionKey::Bypass)) => "Silence or restore this connection without changing its depth.",
            Some(Hit::RouteOption(OptionKey::Remove)) => "Remove this connection and reset its routing options.",
            Some(Hit::MorphJump) if self.matrix.first()==0 => "Return to the previous sound position and selected connection.",
            Some(Hit::MorphJump) => "Jump to the four scene morphs at the top of the matrix.",
            Some(Hit::Response(_))=>"Choose a response or draw a custom curve for this connection.",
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
            Some(Hit::ExpressiveSetup)=>"One-click setup: Blend amp, MPE lower zone, Bow Swell on Gesture 1 routed Per note to Morph 2.",
            Some(Hit::BodyPlace)=>"Place Body resonator after filters (default), before filters, or in parallel with the filter rack.",
            Some(Hit::GestureMode)=>"Switch between visual Gesture shaping and compiled Formula evaluation.",
            Some(Hit::GestureRecipe)=>"Load a one-click EaganMatrix-style gesture recipe (Bow Swell, Strike vs Bow, Keyboard Tilt, Pressure × Slide, Touch Vibrato, Resonance Duck).",
            Some(Hit::GestureDriver)=>"Primary expressive signal feeding this gesture shaper.",
            Some(Hit::GestureCombine)=>"How Curve, Key (X) tilt and Slide (Y) combine into the gesture output.",
            Some(Hit::GestureRise)=>"Attack rise smoothing time in ms for this gesture output.",
            Some(Hit::GesturePersist)=>"Asymmetric persistence decay time in ms when the gesture falls.",
            Some(Hit::GestureBar(0))=>"Curve shaping exponent: left is concave/sensitive, center is linear, right is convex/gradual.",
            Some(Hit::GestureBar(1))=>"Key (X) tilt across the 88-key range: left favors bass, right favors treble.",
            Some(Hit::GestureBar(2))=>"Slide (Y) scaling depth: left inverts slide, center is neutral, right scales up with slide.",
            Some(Hit::ActiveFilter)=> "Filter by the last selected source. Click a source tile to change the filter.",
            Some(Hit::Page(Page::Active))=>"Inspect all assignments, including muted and paused routes. Drag a source to Via to control another route's depth.",
            Some(Hit::EnvMarker(_,true))=>"Choose the first point in the loop. Playback repeats from here to Hold until release.",
            Some(Hit::EnvMarker(_,false))=>"Choose the sustain point. On key release, follow the remaining points from the current level.",
            Some(Hit::Network(n))=>["Phase modulation shifts the waveform read position. Start with small amounts.","Frequency modulation can reverse the carrier. Each row receives all three columns.","Ring modulation multiplies the carrier by each selected oscillator."][n],
            Some(Hit::Speed(_))=>"Drag horizontally for free timing. Select Hz to leave tempo sync.",
            Some(Hit::Lfo(4..,LfoButton::Mode))=>"Sustain waits at Hold. Loop repeats from the selected start until release. Once plays through.",
            Some(Hit::Curve(_))=>"Click to add a point. Drag points or hollow bend handles. Shift snaps points to the grid. Right-click removes a point or straightens a bend.",
            Some(Hit::Lfo(_,LfoButton::Custom))=>"Switch between your editable curve and the continuous Shape control. Your drawing is retained.",
            Some(Hit::Lfo(_,LfoButton::Division))=>"Choose free rate or a host tempo division. Playback uses 120 BPM when tempo is unavailable.",
            Some(Hit::Lfo(_,LfoButton::Mode))=>"Restart on a new note, run freely across notes, or hold the end of a single cycle.",
            Some(Hit::Lfo(_,LfoButton::Key))=>"Track pitch from middle C. Each octave doubles or halves the LFO rate.",
            Some(Hit::Lfo(_,LfoButton::Stereo))=>"Offset the right channel’s LFO phase in 45 degree steps, including its scene routes.",
            Some(Hit::Lfo(_,LfoButton::Reset))=>"Restore this LFO’s original curve and playback options.",
            Some(Hit::Page(Page::Motion(_)))=>"Edit LFO curves, timing, stereo phase, modulation envelopes and random rates.",
            Some(Hit::Page(Page::Matrix)) => "Scroll through scene and sound destinations. Drag a cell to edit or right-click to clear.",
            _ if self.selected.is_some() => "Drag right or up to increase depth. Click another source to switch. Press Tab to return to control values.",
            _ if self.controls.solo().is_some()=>"Solo edits the scene directly. Morph inputs are paused. Press Escape to hear the full mix.",
            _ if self.armed.is_some() => "Recall a scene to copy its moves, or change controls. Save writes only the differences from Base.",
            _ => "Drag a source onto a knob or scene, or hover over a source and press Tab to edit depths.",
        }.into()
    }
}
impl Surface {
    fn near_node(&self, x: f32, y: f32) -> Option<usize> {
        self.controls.design.read().pad.nodes[..SLOTS.len()]
            .iter()
            .position(|&v| {
                let (a, b) = screen(v);
                (x - a).hypot(y - b) < 12.
            })
    }
    fn plot_edit(&mut self, cx: &mut EventContext, action: usize, x: f32, y: f32) {
        let graph = if action == 8 {
            GENERATOR_GRAPH
        } else {
            ORBIT_GRAPH
        };
        let v = [
            ((x - graph.0) / graph.2).clamp(0., 1.),
            ((y - graph.1) / graph.3).clamp(0., 1.),
        ];
        match action {
            0..=3 => self.controls.design.write().pad.nodes[action] = v,
            11..=42 => self.controls.design.write().pad.path[action - 11] = v,
            6 => {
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
                let mut d = self.controls.design.write();
                let pad = &mut d.pad;
                if pad.count >= 32 {
                    for j in 1..16 {
                        pad.path[j] = pad.path[2 * j];
                    }
                    pad.count = 16;
                }
                pad.path[pad.count as usize] = v;
                pad.count += 1;
            }
            _ => return,
        }
        self.bank_edited(cx);
    }
}
