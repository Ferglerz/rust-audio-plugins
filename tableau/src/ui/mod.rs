mod availability;
use availability::{Availability, State as ControlState};
mod choices;
mod eq;
mod events;
mod fields;
mod inspector;
mod layout;
mod library;
mod matrix;
mod menu_icons;
mod navigation;
mod pads;
mod paint;
mod plots;
mod response;
mod routing;
pub(crate) mod scope;
mod scroll;
mod sources;

use crate::assets::Kind;
use crate::modulation::{Lfo, DIVISIONS, MAPS, MODES};
use crate::morph::{connection, scene_drop, Preview, Route};
use crate::{engine::Frame, params::Controls, patch::*, Monitor};
use layout::*;
use nih_plug::prelude::{Editor, Param};
use nih_plug_vizia::{
    create_vizia_editor,
    vizia::{
        prelude::*,
        vg::{Color as Ink, FontId},
    },
    ViziaTheming,
};
use pleasant_ui::{
    draw::EditorViewport, load_font_once, piano::Piano, playable_keyboard::PlayableKeyboard,
    point_in_rect, start_frame_timer, Draw, FONT_JETBRAINS_MONO,
};
use std::{cell::Cell, rc::Rc, sync::Arc};

pub use layout::SIZE;
pleasant_ui::appearance_store!("Tableau");
const PIANO: Piano = Piano::new(KEYS, 21, 108);

pub(super) const MAX_SCENE_NAME: usize = 10;

pub(super) struct SceneRename {
    pub slot: usize,
    pub text: String,
    pub cursor: usize,
    pub anchor: usize,
    pub blink_start: std::time::Instant,
}

impl SceneRename {
    pub fn new(slot: usize, text: String) -> Self {
        let len = text.len();
        Self {
            slot,
            text,
            cursor: len,
            anchor: 0,
            blink_start: std::time::Instant::now(),
        }
    }

    pub fn selection(&self) -> std::ops::Range<usize> {
        self.cursor.min(self.anchor)..self.cursor.max(self.anchor)
    }

    fn reset_blink(&mut self) {
        self.blink_start = std::time::Instant::now();
    }

    fn is_word_char(ch: char) -> bool {
        ch.is_ascii_alphanumeric() || ch == '_'
    }

    fn prev_char(&self, pos: usize) -> usize {
        self.text[..pos]
            .char_indices()
            .next_back()
            .map_or(0, |(i, _)| i)
    }

    fn next_char(&self, pos: usize) -> usize {
        pos + self.text[pos..].chars().next().map_or(0, char::len_utf8)
    }

    pub fn prev_word(&self, mut pos: usize) -> usize {
        while pos > 0 {
            let prev = self.prev_char(pos);
            if self.text[prev..pos].chars().any(Self::is_word_char) {
                break;
            }
            pos = prev;
        }
        while pos > 0 {
            let prev = self.prev_char(pos);
            if !self.text[prev..pos].chars().any(Self::is_word_char) {
                break;
            }
            pos = prev;
        }
        pos
    }

    pub fn next_word(&self, mut pos: usize) -> usize {
        let len = self.text.len();
        while pos < len {
            let next = self.next_char(pos);
            if self.text[pos..next].chars().any(Self::is_word_char) {
                break;
            }
            pos = next;
        }
        while pos < len {
            let next = self.next_char(pos);
            if !self.text[pos..next].chars().any(Self::is_word_char) {
                break;
            }
            pos = next;
        }
        pos
    }

    pub fn select_all(&mut self) {
        self.anchor = 0;
        self.cursor = self.text.len();
        self.reset_blink();
    }

    pub fn replace_selection(&mut self, insert: &str) {
        let sel = self.selection();
        let remaining = MAX_SCENE_NAME.saturating_sub(self.text.len() - sel.len());
        let filtered: String = insert
            .chars()
            .filter(|&ch| ch.is_ascii_graphic() || ch == ' ')
            .take(remaining)
            .collect();
        self.text.replace_range(sel.clone(), &filtered);
        self.cursor = sel.start + filtered.len();
        self.anchor = self.cursor;
        self.reset_blink();
    }

    pub fn erase_char(&mut self, backwards: bool) {
        if self.cursor == self.anchor {
            self.anchor = if backwards {
                self.prev_char(self.cursor)
            } else {
                self.next_char(self.cursor)
            };
        }
        self.replace_selection("");
    }

    pub fn erase_word(&mut self, backwards: bool) {
        if self.cursor == self.anchor {
            self.anchor = if backwards {
                self.prev_word(self.cursor)
            } else {
                self.next_word(self.cursor)
            };
        }
        self.replace_selection("");
    }

    pub fn erase_to_edge(&mut self, backwards: bool) {
        if self.cursor == self.anchor {
            self.anchor = if backwards { 0 } else { self.text.len() };
        }
        self.replace_selection("");
    }

    pub fn move_to(&mut self, pos: usize, selecting: bool) {
        self.cursor = pos.min(self.text.len());
        if !selecting {
            self.anchor = self.cursor;
        }
        self.reset_blink();
    }

    pub fn place_cursor_at_x(&mut self, rel_x: f32) {
        let col = (rel_x / 7.8).round().max(0.) as usize;
        self.cursor = self
            .text
            .char_indices()
            .nth(col)
            .map_or(self.text.len(), |(i, _)| i);
        self.anchor = self.cursor;
        self.reset_blink();
    }
}

struct Surface {
    controls: Arc<Controls>,
    monitor: Arc<Monitor>,
    keyboard: Rc<PlayableKeyboard>,
    font: Cell<Option<FontId>>,
    label: Cell<Option<FontId>>,
    bold: Cell<Option<FontId>>,
    page: Page,
    assets: sources::AssetEditor,
    last_editor: [Page; TABS.len()],
    last_osc: usize,
    highlight: Option<(Rect, std::time::Instant)>,
    response: Option<response::Editor>,
    network: usize,
    expression: Option<(usize, String)>,
    record_path: bool,
    history: crate::program::History,
    dirty: Cell<bool>,
    paint_state: std::cell::RefCell<Option<Availability>>,
    browser: library::Browser,
    scope: std::cell::RefCell<scope::Analyzer>,
    motion_trace: std::cell::RefCell<paint::MotionTrace>,
    armed: Option<usize>,
    selected: Option<usize>,
    last_source: usize,
    timing: bool,
    active_first: usize,
    scroll: scroll::State,
    inspector: inspector::Inspector,
    menu: Option<choices::Menu>,
    previous: Page,
    slide: Option<(Page, std::time::Instant)>,
    animating: Rc<Cell<bool>>,
    rack_motion: Cell<Option<paint::RackMotion>>,
    rack_first: usize,
    eq_expanded: bool,
    vocoder_expanded: bool,
    eq_transition: Option<std::time::Instant>,
    filtered: bool,
    orbit_menu: bool,
    group_menu: bool,
    tab_down: bool,
    matrix: matrix::State,
    confirm_clear: bool,
    rename: Option<SceneRename>,
    hover: Option<(f32, f32)>,
    drag: Option<events::Drag>,
}

impl Surface {
    fn new(controls: Arc<Controls>, monitor: Arc<Monitor>, keyboard: Rc<PlayableKeyboard>) -> Self {
        Self {
            controls,
            monitor,
            keyboard,
            font: Cell::new(None),
            label: Cell::new(None),
            bold: Cell::new(None),
            page: Page::default(),
            assets: Default::default(),
            last_editor: TABS.map(|t| t.0),
            last_osc: 0,
            highlight: None,
            response: None,
            network: 0,
            expression: None,
            record_path: false,
            history: Default::default(),
            dirty: Cell::new(false),
            paint_state: Default::default(),
            browser: Default::default(),
            scope: Default::default(),
            motion_trace: Default::default(),
            armed: None,
            selected: None,
            last_source: 0,
            timing: false,
            active_first: 0,
            scroll: Default::default(),
            inspector: Default::default(),
            menu: None,
            previous: Page::default(),
            slide: None,
            animating: Default::default(),
            rack_motion: Default::default(),
            rack_first: 0,
            eq_expanded: false,
            vocoder_expanded: false,
            eq_transition: None,
            filtered: false,
            orbit_menu: false,
            group_menu: false,
            tab_down: false,
            matrix: Default::default(),
            confirm_clear: false,
            rename: None,
            hover: None,
            drag: None,
        }
    }
    fn route(&self, s: usize, i: usize) -> Route {
        self.controls.scene_route(s, i, self.preview())
    }
    fn preview(&self) -> Option<Preview> {
        *self.monitor.preview.read()
    }
    fn cue(&self) -> usize {
        self.controls.cue.value() as usize
    }
    fn sound(&self) -> Patch {
        self.controls.sound(&self.controls.bank.read(), self.cue())
    }
    fn hit_at(&self, x: f32, y: f32) -> Option<Hit> {
        self.raw_hit_at(x, y).filter(|&h| !self.state(h).blocked())
    }
    fn raw_hit_at(&self, x: f32, y: f32) -> Option<Hit> {
        if self.menu.is_some() || self.response.is_some() {
            return None;
        }
        if self.orbit_menu && point_in_rect(x, y, ORBIT_MENU) {
            if point_in_rect(x, y, panel_button(3)) {
                return Some(Hit::OrbitButton(3));
            }
            return ORBIT_OPTIONS
                .into_iter()
                .find(|&i| point_in_rect(x, y, orbit_control(i)))
                .map(|i| Hit::Value(Value::Knob(i)));
        }
        if self.source().is_some() && point_in_rect(x, y, ORBIT_HIT) {
            return (196..=197)
                .find(|&i| point_in_rect(x, y, orbit_control(i)))
                .map(|i| Hit::Value(Value::Knob(i)));
        }
        if point_in_rect(x, y, MOD_STRIP) {
            for open in [false, true] {
                if point_in_rect(x, y, rail_tab(open)) {
                    return Some(Hit::Rail(open));
                }
            }
            if self.inspector.open {
                return self.inspector_hit(x, y);
            }
        }
        if let Page::Sources(osc @ 0..=2) = self.page {
            if self.engines()[osc] == Kind::Table && point_in_rect(x, y, FRAME_STRIP) {
                return Some(Hit::Frame(frame_index(x, self.frame_count(osc))));
            }
        }
        if self.group_menu && self.page == Page::Matrix {
            return (0..GROUPS.len())
                .find(|&i| point_in_rect(x, y, group_tab(i)))
                .map(Hit::MatrixGroup);
        }
        for (i, &(home, _)) in TABS.iter().enumerate() {
            if point_in_rect(x, y, tab(i)) {
                // A second click returns to the rack. Reopening Effects from
                // another section keeps the expanded graph in place.
                if home == Page::Effects && self.page == home && self.eq_expanded {
                    return Some(Hit::EqToggle);
                }
                if home == Page::Effects && self.page == home && self.vocoder_expanded {
                    return Some(Hit::VocToggle);
                }
                if matches!(home, Page::Motion(_)) {
                    return Some(Hit::Page(if self.page.section() == home {
                        self.page
                    } else {
                        self.selected
                            .map(Page::Motion)
                            .unwrap_or(self.last_editor[i])
                    }));
                }
                return Some(Hit::Page(if self.page.section() == home {
                    home
                } else {
                    self.last_editor[i]
                }));
            }
        }
        if self.page == Page::Active && point_in_rect(x, y, (16., 64., 858., 588.)) {
            return self.active_hit(x, y);
        }
        if self.page == Page::Matrix && point_in_rect(x, y, (16., 64., 858., 588.)) {
            return self.matrix_hit(x, y);
        }
        if self.page == Page::Effects && point_in_rect(x, y, (16., 64., 858., 588.)) {
            if point_in_rect(x, y, EQ_TOGGLE) {
                return Some(Hit::EqToggle);
            }
            if point_in_rect(x, y, VOC_TOGGLE) {
                return Some(Hit::VocToggle);
            }
            if let Some(slot) = (0..UNITS).find(|&i| point_in_rect(x, y, chain_item(i))) {
                return Some(Hit::RackSlot(slot));
            }
            if self.eq_expanded {
                return self
                    .eq_point(x, y)
                    .map(Hit::EqPoint)
                    .or_else(|| insert_parameter(crate::effects::EQ, EQ_ROW, x, y));
            }
            if self.vocoder_expanded {
                if point_in_rect(x, y, VOC_ROUTING_BTN) {
                    return Some(Hit::InputAction(InputControl::VocRouting));
                }
                if point_in_rect(x, y, VOC_STEREO_BTN) {
                    return Some(Hit::InputAction(InputControl::VocStereo));
                }
                return insert_parameter(crate::effects::VOCODER, EQ_ROW, x, y);
            }
            return insert_hit(self.controls.view_design().order, self.rack_first, x, y);
        }
        if let Page::Motion(s @ (MAIN_MOD | AUX_MOD)) = self.page {
            for bus in 0..2 {
                if point_in_rect(x, y, audio_bus_gain(bus)) {
                    return Some(Hit::Value(Value::Knob(if bus == 0 {
                        IN_MAIN_GAIN
                    } else {
                        IN_AUX_GAIN
                    })));
                }
                if point_in_rect(x, y, audio_bus_width(bus)) {
                    return Some(Hit::Value(Value::Knob(if bus == 0 {
                        IN_MAIN_WIDTH
                    } else {
                        IN_AUX_WIDTH
                    })));
                }
                if point_in_rect(x, y, audio_bus_channel(bus)) {
                    return Some(Hit::InputAction(InputControl::Channel(bus)));
                }
                if point_in_rect(x, y, audio_bus_feature(bus)) {
                    return Some(Hit::InputAction(InputControl::Feature(bus)));
                }
                if point_in_rect(x, y, audio_bus_stereo(bus)) {
                    return Some(Hit::InputAction(InputControl::StereoEnv(bus)));
                }
                if point_in_rect(x, y, audio_bus_freeze(bus)) {
                    return Some(Hit::InputAction(InputControl::FreezeRing(bus)));
                }
            }
            if point_in_rect(x, y, AUDIO_THRU_BTN) {
                return Some(Hit::InputAction(InputControl::Thru));
            }
            if point_in_rect(x, y, AUDIO_GATE_SRC_BTN) {
                return Some(Hit::InputAction(InputControl::GateSource));
            }
            if point_in_rect(x, y, AUDIO_GATE_PITCH_BTN) {
                return Some(Hit::InputAction(InputControl::GatePitch));
            }
            if point_in_rect(x, y, AUDIO_THRU_BAR) {
                return Some(Hit::Value(Value::Knob(IN_THRU_LEVEL)));
            }
            if point_in_rect(x, y, AUDIO_GATE_BAR) {
                return Some(Hit::Value(Value::Knob(IN_GATE_THRESH)));
            }
            if point_in_rect(x, y, AUDIO_AUX_SEND_BTN) {
                return Some(Hit::InputAction(InputControl::AuxSend));
            }
            if point_in_rect(x, y, AUDIO_BODY_EXCITE_BTN) {
                return Some(Hit::InputAction(InputControl::BodyExcite));
            }
            if point_in_rect(x, y, AUDIO_BODY_EXCITE_BAR) {
                return Some(Hit::Value(Value::Knob(BODY_EXT_EXCITE)));
            }
            let _ = s;
        }
        if self.page == Page::Oscillators {
            let engines = self.engines();
            for j in 0..3 {
                if engines[j].live() {
                    if point_in_rect(x, y, osc_bus_btn(j)) {
                        return Some(Hit::OscInputBus(j));
                    }
                    if point_in_rect(x, y, osc_capture_sample(j)) {
                        return Some(Hit::CaptureLive(j, false));
                    }
                    if point_in_rect(x, y, osc_capture_table(j)) {
                        return Some(Hit::CaptureLive(j, true));
                    }
                }
            }
        }
        if self.page == Page::Filters && point_in_rect(x, y, FILTER_AUX_SRC) {
            return Some(Hit::InputAction(InputControl::AuxSend));
        }
        if self.page == Page::Paths {
            if point_in_rect(x, y, PATH_EXT_MAIN) {
                return Some(Hit::Value(Value::Knob(AUDIO_EXT_MAIN)));
            }
            if point_in_rect(x, y, PATH_EXT_AUX) {
                return Some(Hit::Value(Value::Knob(AUDIO_EXT_AUX)));
            }
        }
        if self.page == Page::Paths && point_in_rect(x, y, PATH_MATRIX) {
            let start = NETWORK + 9 * self.network;
            if let Some(key) = (start..start + 9)
                .chain([MATRIX_MIX])
                .find(|&k| point_in_rect(x, y, network_cell(k)))
            {
                return Some(Hit::Value(Value::Knob(key)));
            }
        }
        let engines = self.engines();
        if let Page::Sources(j) = self.page {
            if engines[j].player() && point_in_rect(x, y, SAMPLE_WAVE) {
                return Some(Hit::Value(Value::Knob(self.sample_marker(j, x, y))));
            }
        }
        let hit = hit_for(self.page, engines, self.armed, x, y);
        match hit {
            Some(Hit::Capture) if self.controls.solo().is_some() => return None,
            Some(Hit::FinishRouting) if self.source().is_none() => return None,
            Some(Hit::Clear)
                if !self
                    .armed
                    .is_some_and(|i| self.controls.bank.read().slots[i].is_some()) =>
            {
                return None
            }
            Some(Hit::Preset(i) | Hit::Fav(i))
                if self.browser.first + i >= self.browser.entries.len() =>
            {
                return None
            }
            Some(Hit::ClearSearch) if self.browser.query.is_empty() => return None,
            Some(Hit::SaveDirect) if self.browser.naming.is_some() => return None,
            _ => (),
        }
        if self.page.section() == Page::Oscillators {
            for (i, &(page, _)) in self.page.editors().iter().enumerate() {
                if hit == Some(Hit::Page(page)) && point_in_rect(x, y, editor_tab(self.page, i)) {
                    return Some(Hit::Page(match page {
                        Page::Sources(_) => Page::Sources(self.last_osc),
                        Page::Unison(_) => Page::Unison(self.last_osc),
                        _ => page,
                    }));
                }
            }
        }
        if let Some(h @ Hit::Offset(j, row, _)) = hit {
            if self.source().is_some() && !self.state(h).blocked() {
                return Some(Hit::Value(Value::Knob(crate::unison::row_key(j, row % 5))));
            }
        }
        if let Some(Hit::Value(Value::Knob(key))) = hit {
            if self.source().is_some() {
                if let Page::Unison(j) = self.page {
                    if key == stack(j) {
                        let (_, r) = self.locate(key)?;
                        if y >= voice_depth_rect(r, true).1 {
                            return Some(Hit::Value(Value::Knob(cross(j) + 3)));
                        }
                    }
                }
                if let Some(pad) = pads::Pad::find(self.page, key) {
                    return Some(Hit::Value(Value::Knob(pad.axis(y))));
                }
            }
        }
        if self.source().is_none() {
            let env = match (self.page, hit) {
                (Page::Paths, Some(Hit::Envelope)) => Some((ATTACK, ENV_PLOT)),
                (Page::Motion(s @ (2 | 5 | 6)), Some(Hit::Source(_)))
                    if point_in_rect(x, y, AUX_PLOT) =>
                {
                    Some((env_start(s), AUX_PLOT))
                }
                _ => None,
            };
            if let Some((start, r)) = env {
                let f = self.monitor.frame.read();
                let values = if f.voices == 0 {
                    self.sound().knobs
                } else {
                    f.values
                };
                if let Some(j) = plots::envelope_nodes(&values, start, r)
                    .iter()
                    .position(|&(a, b)| (x - a).hypot(y - b) < 9.)
                {
                    return Some(Hit::EnvPoint(start, j));
                }
            }
        }
        // Empty rows have a single action. Once armed, only Save commits them.
        let slot = match hit {
            Some(Hit::Value(Value::Morph(i)) | Hit::Solo(i)) => Some(i),
            Some(Hit::Cue(c)) if c >= FIRST => Some(c - FIRST),
            _ => None,
        };
        if let Some(i) = slot {
            if self.controls.bank.read().slots[i].is_none() {
                return (self.armed != Some(i)).then_some(Hit::Arm(i));
            }
        }
        if self.controls.solo().is_some() && point_in_rect(x, y, CANCEL) {
            return Some(Hit::Cancel);
        }

        if let Page::Motion(s @ 17..=20) = self.page {
            let j = s - 13;
            let mode = self.controls.view_design().curves.shapes[j - 2].mode;
            for start in [false, true] {
                if mode != 2 && (!start || mode == 1) && point_in_rect(x, y, marker(j, start)) {
                    return Some(Hit::EnvMarker(j, start));
                }
            }
        }
        hit
    }
    fn generator(&self) -> usize {
        match self.page {
            Page::Motion(s @ 11..=12) => s - 11,
            _ => 0,
        }
    }
    fn page_gesture(&self) -> Option<usize> {
        match self.page {
            Page::Motion(s @ 23..=24) => Some(s - 23),
            _ => None,
        }
    }
    fn hovered(&self) -> Option<Hit> {
        self.hover.and_then(|(x, y)| self.hit_at(x, y))
    }
    // Vizia normally moves keyboard focus before dispatching Tab. Intercept
    // plain Tab in this single-surface editor so the next press comes back.
    fn listen_for_tab(cx: &mut Context) {
        cx.add_listener(|ui: &mut Surface, cx, event| {
            event.map(|window: &WindowEvent, meta| {
                if matches!(
                    window,
                    WindowEvent::KeyDown(Code::Tab, _) | WindowEvent::KeyUp(Code::Tab, _)
                ) && (cx.is_focused() || cx.focused() == Entity::root())
                {
                    let (x, y) = ui.hover.unwrap_or((-1., -1.));
                    if ui.input(cx, window, x, y) {
                        nih_plug_vizia::consume_window_event(cx, window, meta);
                        cx.needs_redraw();
                    }
                }
            })
        });
    }
    fn display_patch(&self, frame: &Frame) -> Patch {
        let mut patch = self.sound();
        // Match Value::value during routing. Modulated scene weights can even
        // reverse the sign of a depth while the user is trying to edit it.
        if frame.moving
            && self.controls.solo().is_none()
            && self.source().is_none()
            && !matches!(self.page, Page::Matrix | Page::Active)
        {
            patch.knobs = frame.knobs;
            patch.depth = frame.depth;
        }
        if let Some(Preview::Sound(s, i, amount)) = self.preview() {
            patch.preview_route(s, i, amount);
        }
        patch
    }
    fn render(&self, canvas: &mut Canvas, bounds: Rect, light: bool, appearance: &str) {
        let font = load_font_once(canvas, &self.font, FONT_JETBRAINS_MONO);
        let label = load_font_once(
            canvas,
            &self.label,
            nih_plug_vizia::assets::fonts::NOTO_SANS_REGULAR,
        );
        load_font_once(
            canvas,
            &self.bold,
            nih_plug_vizia::assets::fonts::NOTO_SANS_BOLD,
        );
        let Some(mut d) = Draw::new_fitted(canvas, light, bounds, SIZE, font) else {
            return;
        };
        d.ox += LEFT * d.s;
        d.hover = self.hover;
        let mut frame = *self.monitor.frame.read();
        let patch = self.display_patch(&frame);
        if frame.voices == 0 {
            if frame.effects.tail {
                frame.values[..FX].copy_from_slice(&patch.knobs[..FX]);
                frame.values[GLIDE..].copy_from_slice(&patch.knobs[GLIDE..]);
            } else {
                frame.values = patch.knobs;
            }
        }
        self.paint_state.replace(Some(Availability::new(self)));
        if let Some((x, y)) = self.hover {
            if self
                .raw_hit_at(x, y)
                .is_some_and(|h| self.state(h).blocked())
            {
                d.hover = None;
            }
        }
        d.with_readable_style(label, |d| self.paint(d, &patch, &frame, appearance));
        self.paint_state.take();
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        self.controls.set_solo(None);
        *self.monitor.preview.write() = None;
    }
}

impl View for Surface {
    fn element(&self) -> Option<&'static str> {
        Some("tableau")
    }
    fn draw(&self, cx: &mut DrawContext, canvas: &mut Canvas) {
        let b = cx.bounds();
        self.render(
            canvas,
            (b.x, b.y, b.w, b.h),
            prefs().light(),
            prefs().label(),
        );
    }
    fn event(&mut self, cx: &mut EventContext, event: &mut Event) {
        event.map(|window: &WindowEvent, meta| {
            let b = cx.bounds();
            let Some(view) = EditorViewport::fit((b.x, b.y, b.w, b.h), SIZE) else {
                return;
            };
            let (x, y) = view.to_local(cx.mouse().cursorx, cx.mouse().cursory);
            if self.input(cx, window, x - LEFT, y) {
                nih_plug_vizia::consume_window_event(cx, window, meta);
                cx.needs_redraw();
            }
        });
    }
}

pub(super) fn create(controls: Arc<Controls>, monitor: Arc<Monitor>) -> Option<Box<dyn Editor>> {
    create_vizia_editor(
        controls.editor.clone(),
        ViziaTheming::Custom,
        move |cx, gui| {
            let keyboard = Rc::new(PlayableKeyboard::new(monitor.keyboard.clone(), move || {
                gui.request_process()
            }));
            let watch = pleasant_ui::param::ParameterWatch::new(controls.clone());
            let shared = monitor.clone();
            let last = Cell::new(false);
            let previous_learn = Cell::new(0);
            let surface = Surface::new(controls.clone(), monitor.clone(), keyboard.clone());
            let animating = surface.animating.clone();
            surface
                .build(cx, |cx| {
                    Surface::listen_for_tab(cx);
                    start_frame_timer(cx, pleasant_ui::FRAME_INTERVAL, move |cx| {
                        let busy = {
                            let frame = shared.frame.read();
                            frame.voices > 0
                                || frame.effects.tail
                                || frame.moving
                                || frame.peak != [0.; 2]
                        };
                        let previous = last.replace(busy);
                        let learn = shared.learn.load(std::sync::atomic::Ordering::Relaxed);
                        if previous_learn.replace(learn) != learn
                            || animating.get()
                            || keyboard.poll()
                            || watch.changed()
                            || busy
                            || previous
                        {
                            cx.needs_redraw();
                        }
                    });
                })
                .width(Stretch(1.))
                .height(Stretch(1.));
        },
    )
}

#[cfg(test)]
mod tests;
