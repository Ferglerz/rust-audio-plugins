//! Editor permissions follow the editable sound, never individual audio frames.
//! A saved but currently dry stage can still be set up before it is heard.
use super::*;
use crate::{modulation::Design, performance::Zone, studio::pick, timing};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum State {
    Active,
    Quiet(&'static str),
    Blocked(&'static str),
}
use State::*;
impl State {
    pub fn blocked(self) -> bool {
        matches!(self, Blocked(_))
    }
    pub fn alpha(self) -> f32 {
        match self {
            Active => 1.,
            Quiet(_) => 0.72,
            Blocked(_) => 0.46,
        }
    }
    pub fn draw(self, d: &mut Draw, paint: impl FnOnce(&mut Draw)) {
        let (alpha, hover) = (d.alpha_mul, d.hover);
        d.alpha_mul *= self.alpha();
        if self.blocked() {
            d.hover = None;
        }
        paint(d);
        d.alpha_mul = alpha;
        d.hover = hover;
    }
}
const SOLO: State = Blocked("Incoming morphs and Orbit pause in Solo. Exit Solo to edit them.");
const SYNC: State = Blocked("Tempo sync controls the rate. Select Hz to adjust it manually.");
const INACTIVE: State = Blocked(
    "This editor shows an inactive engine. Select that engine in the oscillator menu to edit it.",
);
const SINGLE: State = Blocked("Raise Voices to at least two to use the unison stack.");
const CYCLIC: State =
    Blocked("Choose a cyclic oscillator such as Table, Saw or Pulse to use this control.");
const NO_WAV: State = Blocked("Load a WAV for this oscillator to edit playback or synthesis.");
const DRY: State = Quiet("This effect is dry. Raise Mix to hear these settings.");
const BYPASS: State = Quiet("This effect is bypassed. Turn on its power to hear these settings.");

pub(super) struct Availability {
    k: [f32; N],
    changes: [bool; N],
    engines: [Kind; 3],
    files: [bool; 3],
    slots: [bool; SLOTS.len()],
    solo: bool,
    design: Design,
}

impl Availability {
    pub fn new(ui: &Surface) -> Self {
        let p = ui.sound();
        let design = ui.controls.view_design();
        let lib = ui.controls.view_library();
        let solo = ui.controls.solo().is_some();
        let bank = ui.controls.bank.read();
        let slots = std::array::from_fn(|i| bank.slots[i].is_some());
        let mut files = std::array::from_fn(|j| lib.clips[j].is_some());
        let mut changes = [false; N];
        // Only dependencies of mode switches need motion analysis. A held
        // chord must not enable/disable controls each time an LFO crosses zero.
        let keys = [
            182,
            189,
            199,
            209,
            175,
            176,
            177,
            stack(0),
            stack(1),
            stack(2),
        ];
        let enabled = |s, i| design.modifiers.get(s, i) & crate::modulation::MUTE == 0;
        let modulated = |i: usize| {
            p.depth
                .iter()
                .enumerate()
                .any(|(s, r)| r[i] != 0. && enabled(s, i))
        };
        for &i in &keys {
            changes[i] = modulated(i);
        }
        if !solo {
            let library = ui.controls.library.read();
            let orbit = design.pad.active(&p);
            for (s, slot) in bank.slots.iter().enumerate() {
                let Some(scene) = slot else { continue };
                if !((orbit && !design.pad.disabled[s])
                    || ui.controls.morph[s].amount.value() > 0.
                    || (0..SOURCES.len()).any(|src| ui.controls.scene_route(src, s, None).active()))
                {
                    continue;
                }
                for &i in &keys {
                    changes[i] |= scene.sound.knobs[i] != p.knobs[i]
                        || scene
                            .sound
                            .depth
                            .iter()
                            .enumerate()
                            .any(|(s, r)| r[i] != 0. && enabled(s, i));
                }
                for (j, file) in files.iter_mut().enumerate() {
                    *file |= library.clip_at(j, FIRST + s).is_some();
                }
            }
        }
        Self {
            k: p.knobs,
            changes,
            engines: lib.engines,
            files,
            slots,
            solo,
            design,
        }
    }
    // Bound the lanes that can sound without changing the assignments.
    fn possible_voices(&self, j: usize) -> usize {
        let u = stack(j);
        let max = if self.design.eco { 4 } else { 16 };
        if self.changes[u] {
            max
        } else {
            voice_count(j, &self.k).min(max)
        }
    }
    fn stack(&self, j: usize) -> State {
        if !self.engines[j].cyclic() {
            CYCLIC
        } else if self.possible_voices(j) > 1 {
            Active
        } else if self.design.eco {
            Blocked("Raise Voices to at least two. Eco limits stacks to four voices.")
        } else {
            SINGLE
        }
    }
    fn value(&self, v: Value) -> State {
        match v {
            Value::Depth(_, i) | Value::Knob(i) => self.knob(i),
            Value::SceneDepth(_, i) | Value::Morph(i) if !self.slots[i] => {
                Blocked("Save a scene in this slot to enable morphing.")
            }
            Value::SceneDepth(..) | Value::Morph(_) if self.solo => SOLO,
            _ => Active,
        }
    }
    fn knob(&self, i: usize) -> State {
        let k = &self.k;
        if let Some((slot, column)) = eq_parameter(i) {
            let base = eq_base(slot);
            return match column {
                5 | crate::effects::POWER => Active,
                _ if k[base + crate::effects::POWER] == 0. => BYPASS,
                _ if k[base + 5] == 0. => DRY,
                _ => Active,
            };
        }
        if let Some((unit, column)) = crate::effects::parameter(i) {
            let base = effect(unit);
            return match column {
                5 | crate::effects::POWER => Active,
                _ if k[base + crate::effects::POWER] == 0. => BYPASS,
                _ if k[base + 5] == 0. => DRY,
                _ => Active,
            };
        }
        if !path_enabled(self.engines, i) {
            return CYCLIC;
        }
        if let Some((j, n)) = engine_control(i) {
            let kind = self.engines[j];
            if kind == Kind::LiveCloud && (4..=13).contains(&n) {
                return Active;
            }
            if !(match n {
                0..=13 => kind.player(),
                14..=20 => kind == Kind::Additive,
                _ => kind == Kind::Resynthesis,
            }) {
                return Blocked(match n {
                    0..=13 => "Select Sampler for this oscillator to edit WAV playback.",
                    14..=20 => "Select Additive for this oscillator to edit its partials.",
                    _ => "Select Resynthesis for this oscillator to edit scanning.",
                });
            }
            if kind.file() && !self.files[j] {
                return NO_WAV;
            }
            return match n {
                2 if k[grain(j)] == 1. => Quiet(
                    "Lower Cloud to hear Once or Loop on the sample. Grains use the same WAV.",
                ),
                4..=13 if k[grain(j)] == 0. => {
                    Quiet("Raise Cloud to hear grains from the same WAV.")
                }
                _ => Active,
            };
        }
        for (j, &kind) in self.engines.iter().enumerate() {
            let u = stack(j);
            if i == OSC_SYMMETRY[j] && !kind.supports_symmetry() {
                return Blocked(
                    "Symmetry works with waveforms, Table and Discrete Summation Formula.",
                );
            }
            if (i == WAVE_X[j] || i == WAVE_Y[j]) && kind != Kind::Basic {
                return Blocked(
                    "Choose Sine, Triangle, Saw or Pulse to edit the waveform mix.",
                );
            }
            if kind == Kind::LiveIn
                && (i == OSC_TRACK[j] || (POSITIONS[j] + 1..=POSITIONS[j] + 2).contains(&i))
            {
                return Blocked("Live In passes the input at its original pitch. Select Live Cloud to transpose it.");
            }
            if i == POSITIONS[j]
                && !matches!(kind, Kind::Table | Kind::Basic | Kind::Noise | Kind::Dsf)
            {
                return Blocked(
                    "Choose Table for position, Pulse for width, Noise for tilt or Discrete Summation Formula for brightness.",
                );
            }
            if (i == u || i == VARIATION[j][3]) && !kind.cyclic() {
                return CYCLIC;
            }
            if i == u + 1 || i == u + 2 {
                return self.stack(j);
            }
            if (i == u + 3 || i == u + 4) && !matches!(kind, Kind::Table | Kind::Noise | Kind::Dsf)
            {
                return Blocked(
                    "Select Table, Noise or Discrete Summation Formula for this oscillator.",
                );
            }
            if i == SYNC_DEPTH + j && !self.changes[175 + j] {
                let src = crate::studio::modulator(j, k[175 + j]);
                if !self.engines[src].cyclic() {
                    return Blocked("Choose a cyclic modulator to provide Sync resets.");
                }
            }
            let t = FILTER_TONES[j];
            if i == t + 3 && k[t + 2] == 0. {
                return Quiet("Raise Drive to hear this filter shaper.");
            }
            if i == t + 6 {
                // A filter's delay can also feed the next filter via Crossfeed.
                let order = crate::filters::Chain::new(k).order;
                let index = order.iter().position(|&id| id == j).unwrap();
                let next = order[(index + 1) % FILTERS];
                if !(k[170] < 1. && feedback(k, j) || k[170] > 0. && feedback(k, next)) {
                    return Quiet("Raise Return or blend in a comb core on a path using this tap.");
                }
            }
            if i == t + 5 && !feedback(k, j) {
                return Quiet("Raise Return to hear feedback damping.");
            }
            for keys in [LOWER[j], UPPER[j]] {
                if keys[1..].contains(&i) && k[keys[0]] == 0. {
                    return Quiet("Raise this oscillator's companion Level to hear it.");
                }
            }
        }
        if STAGES
            .iter()
            .any(|&d| (i == d + 1 || i == curve_y(d)) && k[d] == 0.)
        {
            return Quiet("Raise Drive to hear this shaper.");
        }
        match i {
            RATE_1..=20 => {
                let l = &self.design.lfos[(i - RATE_1) / 2];
                if i % 2 == 1 && l.division != 0 {
                    SYNC
                } else if i % 2 == 0 && l.custom {
                    Blocked(
                        "The drawn curve sets the shape. Switch Custom to Classic to use Shape.",
                    )
                } else {
                    Active
                }
            }
            170..=173 if !(0..FILTERS).any(|j| !self.design.bypass.filters[j] && feedback(k, j)) => {
                Quiet("Raise a filter Return to hear the feedback loop.")
            }
            172 if k[171] == 0. => Quiet("Raise Drive to hear the selected shape."),
            MATH..ORBIT => {
                let start = i - (i - MATH) % 7;
                let op = pick(k[start], crate::studio::OPS.len());
                if i == start || self.changes[start] {
                    Active
                } else if op == 0 {
                    Blocked("Choose a macro operation other than Manual to use the processor.")
                } else if i == start + 2 && !matches!(op, 1..=4 | 7 | 8) {
                    Blocked("This operation uses X only. Choose Add, Multiply, Min, Max, Hold or Compare to use Y.")
                } else {
                    Active
                }
            }
            ORBIT..GRAIN if self.solo => SOLO,
            199..=201
                if self.design.pad.count < 2
                    && !(i == 200 && (k[209] > 0. || self.changes[209])) =>
            {
                Blocked("Record an Orbit path to enable playback. Jitter can also use Speed.")
            }
            200 | 201
                if pick(k[199], 6) == 0
                    && !self.changes[199]
                    && !(i == 200 && (k[209] > 0. || self.changes[209])) =>
            {
                Blocked("Choose a playback mode other than Manual to move along the path.")
            }
            225..=237 | BODY_REL_DAMP | BODY_B_MATERIAL | BODY_B_TUNE | BODY_COUPLING | BODY_COUPLING_PRESS
                if k[BODY] == 0. && k[226] == 0. && k[227] == 0. =>
            {
                Quiet("Raise Resonance mix and either Strike or Bow to hear the resonator.")
            }
            225..=237 | BODY_REL_DAMP | BODY_B_MATERIAL | BODY_B_TUNE | BODY_COUPLING | BODY_COUPLING_PRESS
                if k[BODY] == 0. => Quiet("Raise Resonance mix to hear the resonator."),
            BODY..=237 | BODY_REL_DAMP | BODY_B_MATERIAL | BODY_B_TUNE | BODY_COUPLING | BODY_COUPLING_PRESS
                if k[226] == 0. && k[227] == 0. && !matches!(i, 226 | 227) =>
            {
                Quiet("Raise Strike or Bow to excite the resonator.")
            }
            BODY_B_MATERIAL | BODY_B_TUNE | BODY_COUPLING | BODY_COUPLING_PRESS
                if self.design.body_topology == crate::studio::BodyTopology::Single =>
            {
                Quiet("Switch Resonance topology to Parallel or Serial to use Body B and Coupling.")
            }
            SHAPE..=288 if curve_users(k).is_empty() => {
                Quiet("Enable Waveshaper and raise Mix, choose Drawn with drive or select Curve on a macro.")
            }
            _ => Active,
        }
    }
    fn inspecting_inactive(&self, ui: &Surface, i: usize) -> bool {
        let (Page::Oscillators(j), Some((osc, kind))) = (ui.page, ui.assets.inspect) else {
            return false;
        };
        j == osc
            && kind != self.engines[j]
            && (i == POSITIONS[j]
                || i == WAVE_X[j]
                || i == WAVE_Y[j]
                || engine_control(i).is_some_and(|(owner, _)| owner == j)
                || (stack(j)..stack(j) + 5).contains(&i))
    }
    fn hit(&self, ui: &Surface, h: Hit) -> State {
        match h {
            Hit::Wave(i) | Hit::Value(Value::Knob(i)) if self.inspecting_inactive(ui, i) => {
                INACTIVE
            }
            Hit::Value(v) | Hit::Response(v) | Hit::Via(v) | Hit::Silence(v) => self.value(v),
            Hit::Wave(i) | Hit::EqPoint(_, i) => self.knob(i),
            Hit::Speed(j) if self.design.curves.shapes[j - 2].division != 0 => SYNC,
            Hit::Offset(crate::unison::SpreadRow::Osc { osc: j, stack: true, .. }, v) => {
                let state = self.stack(j);
                if state.blocked() {
                    return state;
                }
                if v >= self.possible_voices(j) {
                    Blocked("Increase the unison voice count to edit this lane.")
                } else {
                    Active
                }
            }
            Hit::TimingValue(v, _) => {
                let state = self.value(v);
                let (s, i, scene) = routing::parts(v);
                let t = &self.design.timing;
                if !state.blocked()
                    && t.0[timing::LIMIT - 1].key != 0
                    && t.get(timing::id(s, if scene { N + i } else { i }))
                        .is_none()
                {
                    Blocked("All 32 timing slots are in use. Turn off smoothing and steps on another assignment to free one.")
                } else {
                    state
                }
            }
            Hit::Delete(Value::SceneDepth(..)) | Hit::RouteOption(OptionKey::Remove)
                if self.solo =>
            {
                SOLO
            }
            Hit::RouteOption(OptionKey::Remove) => Active,
            Hit::RouteOption(_) => self.value(ui.matrix.selected()),
            Hit::Cue(c) if c >= FIRST && matches!(ui.drag, Some(events::Drag::Route(_))) => {
                self.value(Value::Morph(c - FIRST))
            }
            Hit::OrbitPad | Hit::OrbitButton(0 | 1 | 3 | 4 | 6 | 7) if self.solo => SOLO,
            Hit::OrbitButton(1 | 6) if self.design.pad.count < 2 => {
                Blocked("Record an Orbit path to enable playback or loop closure.")
            }
            Hit::Generator(3) if self.design.generators[ui.generator()].mode == 0 => {
                Blocked("Select a playback mode or draw a curve to enable the generator clock.")
            }
            Hit::LibraryOption(LibraryControl::Clear)
                if self.design.midi[ui.browser.target] == 0 =>
            {
                Blocked("Assign a MIDI controller first. Click Listening to cancel MIDI learn.")
            }
            Hit::LibraryOption(LibraryControl::Learn)
                if ui.browser.target >= 4
                    && self.solo
                    && ui.monitor.learn.load(std::sync::atomic::Ordering::Relaxed) == 0 =>
            {
                SOLO
            }
            _ => Active,
        }
    }
}

impl Surface {
    pub(super) fn state(&self, h: Hit) -> State {
        match h {
            Hit::History(redo) => {
                if (if redo {
                    &self.history.redo
                } else {
                    &self.history.undo
                })
                .is_empty()
                {
                    Blocked(if redo {
                        "Undo a change before using Redo."
                    } else {
                        "No editor changes to undo."
                    })
                } else {
                    Active
                }
            }
            Hit::Priority if self.controls.playing_mode() == crate::performance::Mode::Poly => {
                Quiet("Note priority applies in Mono and Legato.")
            }
            Hit::Range | Hit::Takeover => {
                if self.controls.setup.read().zone == Zone::Off {
                    Blocked(
                        "Choose the lower or upper MPE zone to enable member bend and takeover.",
                    )
                } else {
                    Active
                }
            }
            Hit::Wavetable(TableTool::Paste) if self.assets.clipboard.is_none() => {
                Blocked("Copy a frame before pasting.")
            }
            Hit::Import
            | Hit::Restore
            | Hit::Period
            | Hit::DuplicateFrame
            | Hit::DeleteFrame
            | Hit::Frame(_)
            | Hit::Pencil
            | Hit::Wavetable(_) => {
                if let Page::Oscillators(j) = self.page {
                    let lib = self.controls.view_library();
                    if self.engines()[j] != lib.engines[j] {
                        return INACTIVE;
                    }
                    if h == Hit::Restore {
                        if lib.engines[j].file() && lib.clips[j].is_none() {
                            return NO_WAV;
                        }
                        if lib.engines[j] == Kind::Table && lib.tables[j].is_none() {
                            return Blocked("The factory wavetable is already in use.");
                        }
                    }
                    if h == Hit::DeleteFrame && self.frame_count(j) <= 2 {
                        return Blocked("Keep at least two frames for interpolation.");
                    }
                    if h == Hit::Wavetable(TableTool::Tween) && self.frame_count(j) <= 2 {
                        return Blocked(
                            "Duplicate a frame to create an interior frame for interpolation.",
                        );
                    }
                    if h == Hit::DuplicateFrame && self.frame_count(j) >= 60 {
                        return Blocked("This table has reached its 60-frame limit.");
                    }
                }
                Active
            }
            Hit::OscRate(_)
            | Hit::Delete(Value::SceneDepth(..))
            | Hit::EqPoint(..)
            | Hit::Wave(_)
            | Hit::Value(_)
            | Hit::Response(_)
            | Hit::Via(_)
            | Hit::Silence(_)
            | Hit::Speed(_)
            | Hit::Offset(..)
            | Hit::TimingValue(..)
            | Hit::RouteOption(_)
            | Hit::MotionGraph
            | Hit::OrbitButton(_)
            | Hit::OrbitPad
            | Hit::Generator(3)
            | Hit::LibraryOption(_)
            | Hit::Cue(FIRST..) => {
                if let Some(a) = self.paint_state.borrow().as_ref() {
                    a.hit(self, h)
                } else {
                    Availability::new(self).hit(self, h)
                }
            }
            _ => Active,
        }
    }
    pub(super) fn knob_state(&self, i: usize) -> State {
        self.state(Hit::Value(Value::Knob(i)))
    }
    pub(super) fn free_orbit(&self) -> bool {
        if let Some(a) = self.paint_state.borrow().as_ref() {
            pick(a.k[199], 6) == 5
        } else {
            pick(self.sound().knobs[199], 6) == 5
        }
    }
    pub(super) fn effective_voices(&self, j: usize, k: &[f32; N]) -> usize {
        if !self.controls.library.read().engines[j].cyclic() {
            1
        } else if self.controls.design.read().eco {
            voice_count(j, k).min(4)
        } else {
            voice_count(j, k)
        }
    }
    pub(super) fn destination_name(&self, i: usize) -> &'static str {
        if let Some((crate::effects::CHORUS, col @ 0..=4)) = crate::effects::parameter(i) {
            if self.controls.view_design().chorus_mode != crate::effects::ChorusMode::Modern {
                return [
                    "Chorus rate",
                    "Chorus depth",
                    "Chorus color",
                    "Chorus width",
                    "Chorus noise",
                ][col];
            }
        }
        if let Some((j, 4)) = engine_control(i) {
            if self.engines()[j] == Kind::LiveCloud {
                return ["A lookback", "B lookback", "C lookback"][j];
            }
        }
        if let Some(j) = (0..3).find(|&j| stack(j) == i) {
            return ["A voices", "B voices", "C voices"][j];
        }
        if let Some(j) = POSITIONS.iter().position(|&p| p == i) {
            return match self.controls.library.read().engines[j] {
                Kind::Basic => ["A pulse width", "B pulse width", "C pulse width"][j],
                Kind::Noise => ["A color tilt", "B color tilt", "C color tilt"][j],
                _ => NAMES[i],
            };
        }
        if let Some(j) = (0..3).find(|&j| i == stack(j) + 3) {
            if self.controls.library.read().engines[j] == Kind::Noise {
                return ["A stereo width", "B stereo width", "C stereo width"][j];
            }
        }
        if let Some(j) = (0..3).find(|&j| i == stack(j) + 4) {
            if self.controls.library.read().engines[j] == Kind::Noise {
                return ["A noise density", "B noise density", "C noise density"][j];
            }
        }
        NAMES[i]
    }
    pub(super) fn display_value(&self, i: usize, n: f32) -> String {
        if let Some((j, control @ (4 | 6))) = engine_control(i) {
            if self.engines()[j] == Kind::LiveCloud {
                if control == 4 {
                    return format!("{:.0} ms", sources::lookback(n) * 1000.);
                }
                let limit = if self.controls.design.read().eco {
                    3.
                } else {
                    10.
                };
                return format!("{:.1}×", 1. + limit * n);
            }
        }
        if i == 200 && self.free_orbit() {
            return format!("{:.2} Hz", crate::studio::pad_speed(n, 1., 120.));
        }
        if let Some((crate::effects::CHORUS, _)) = crate::effects::parameter(i) {
            return crate::effects::readout_with_mode(
                i,
                n,
                self.controls.view_design().chorus_mode,
            );
        }
        let text = readout(i, n);
        if self.controls.design.read().eco {
            if i == 236 && pick(n, 29) > 8 {
                return format!("{text} → 12");
            }
            if (0..3).any(|j| i == grain(j) + 3) && n > 0.3 {
                return format!("{text} → 4×");
            }
        }
        text
    }
}

pub(super) fn macro_rate(sync: bool, n: f32) -> String {
    if sync {
        let labels = crate::studio::choices(200).unwrap();
        labels[pick(n, labels.len())].into()
    } else {
        format!("{:.2} Hz", rate(n))
    }
}

fn uses_core(k: &[f32; N], j: usize, kinds: std::ops::RangeInclusive<usize>) -> bool {
    let [x, y] = core_axes(j);
    core_corners(j)
        .into_iter()
        .zip(core_weights(k[x], k[y]))
        .any(|(id, w)| w > 0. && kinds.contains(&pick(k[id], crate::studio::CORES.len())))
}
pub(super) fn feedback(k: &[f32; N], j: usize) -> bool {
    let t = FILTER_TONES[j];
    k[t + 4] > 0.
        || uses_core(
            k,
            j,
            crate::studio::CORE_COMB_PLUS..=crate::studio::CORE_PIPE,
        )
}
pub(super) fn curve_users(k: &[f32; N]) -> String {
    let mut users = Vec::new();
    let base = effect(crate::effects::SHAPER);
    if k[base + crate::effects::POWER] * k[base + 5] > 1e-6 {
        users.push("Waveshaper");
    }
    for (j, t) in FILTER_TONES.into_iter().enumerate() {
        if k[t + 2] > 0. && pick(k[t + 3], crate::studio::SHAPES.len()) == 8 {
            users.push(["F1", "F2", "F3"][j]);
        }
    }
    if k[171] > 0. && pick(k[172], crate::studio::MEMORYLESS_SHAPES) == 8
        && (0..FILTERS).any(|j| feedback(k, j))
    {
        users.push("feedback");
    }
    for (i, name) in [(182, "Macro 1"), (189, "Macro 2")] {
        if pick(k[i], 13) == 10 {
            users.push(name);
        }
    }
    if users.is_empty() {
        String::new()
    } else {
        format!("Used by {}.", users.join(", "))
    }
}
