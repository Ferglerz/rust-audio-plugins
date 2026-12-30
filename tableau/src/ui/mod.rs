mod availability;
use availability::{Availability, State as ControlState};
mod capture;
mod choices;
mod eq;
mod events;
mod fields;
mod inputs;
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
mod tracks;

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
    wake: Box<dyn Fn()>,
    font: Cell<Option<FontId>>,
    label: Cell<Option<FontId>>,
    bold: Cell<Option<FontId>>,
    page: Page,
    assets: sources::AssetEditor,
    last_overview: Page,
    last_osc: usize,
    accordion: Option<([f32; 2], std::time::Instant)>,
    highlight: Option<(Rect, std::time::Instant)>,
    recent_scroll: Option<(Value, std::time::Instant)>,
    response: Option<response::Editor>,
    expression: Option<(usize, String)>,
    record_path: bool,
    history: crate::program::History,
    capture: Option<capture::Take>,
    body_status: Option<&'static str>,
    dirty: Cell<bool>,
    paint_state: std::cell::RefCell<Option<Availability>>,
    browser: library::Browser,
    scope: std::cell::RefCell<scope::Analyzer>,
    motion_trace: std::cell::RefCell<paint::MotionTrace>,
    armed: Option<usize>,
    armed_from: Option<Box<Patch>>,
    selected: Option<usize>,
    last_source: usize,
    last_group_source: [usize; ModGroup::ALL.len()],
    timing: bool,
    active_first: usize,
    scroll: scroll::State,
    inspector: inspector::Inspector,
    menu: Option<choices::Menu>,
    previous: Page,
    back: Vec<Page>,
    input_pages: [usize; 2],
    slide: Option<(Page, std::time::Instant)>,
    animating: Rc<Cell<bool>>,
    started: std::time::Instant,
    scene_swap: std::cell::RefCell<Option<paint::SceneSwap>>,
    scene_swap_seq: Cell<u64>,
    rack_motion: Cell<Option<paint::RackMotion>>,
    rack_first: usize,
    eq_expanded: bool,
    vocoder_expanded: bool,
    shaper_expanded: bool,
    expanded_filter: usize,
    eq_transition: Option<std::time::Instant>,
    filtered: bool,
    orbit_menu: bool,
    orbit_latch: bool,
    orbit_tracking: bool,
    orbit_expanded: bool,
    orbit_slide: Option<(f32, std::time::Instant)>,
    galaxy: std::cell::RefCell<paint::GalaxyState>,
    invader: Rc<std::cell::RefCell<paint::Invader>>,
    invader_chord: Rc<Cell<bool>>,
    group_menu: bool,
    tab_down: bool,
    alt_down: bool,
    alt_tap: bool,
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
            wake: Box::new(|| {}),
            font: Cell::new(None),
            label: Cell::new(None),
            bold: Cell::new(None),
            page: Page::default(),
            assets: Default::default(),
            last_overview: Page::default(),
            last_osc: 0,
            accordion: None,
            highlight: None,
            recent_scroll: None,
            response: None,
            expression: None,
            record_path: false,
            history: Default::default(),
            capture: None,
            body_status: None,
            dirty: Cell::new(false),
            paint_state: Default::default(),
            browser: Default::default(),
            scope: Default::default(),
            motion_trace: Default::default(),
            armed: None,
            armed_from: None,
            selected: None,
            last_source: 0,
            last_group_source: ModGroup::ALL.map(ModGroup::default_source),
            timing: false,
            active_first: 0,
            scroll: Default::default(),
            inspector: Default::default(),
            menu: None,
            previous: Page::default(),
            back: Vec::new(),
            input_pages: [0; 2],
            slide: None,
            animating: Default::default(),
            started: std::time::Instant::now(),
            scene_swap: Default::default(),
            scene_swap_seq: Cell::new(0),
            rack_motion: Default::default(),
            rack_first: 0,
            eq_expanded: false,
            vocoder_expanded: false,
            shaper_expanded: false,
            expanded_filter: 0,
            eq_transition: None,
            filtered: false,
            orbit_menu: false,
            orbit_latch: false,
            orbit_tracking: false,
            orbit_expanded: false,
            orbit_slide: None,
            galaxy: Default::default(),
            invader: Default::default(),
            invader_chord: Default::default(),
            group_menu: false,
            tab_down: false,
            alt_down: false,
            alt_tap: false,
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
    fn view_state(&self) -> ViewState {
        let p = self.sound();
        ViewState {
            expanded_filter: self.expanded_filter,
            cloud: std::array::from_fn(|j| {
                p.knobs[grain(j)] > 0.001
                    || p.depth.iter().any(|row| row[grain(j)] != 0.)
                    || self.highlight.is_some()
                        && matches!(
                            self.inspector.target,
                            Value::Knob(k) if engine_control(k)
                                .is_some_and(|(osc, slot)| osc == j && (4..=13).contains(&slot))
                        )
            }),
        }
    }
    fn rack_expanded(&self) -> bool {
        self.eq_expanded || self.vocoder_expanded || self.shaper_expanded
    }

    fn sound(&self) -> Patch {
        let frame = self.monitor.frame.read();
        self.controls.sound_at(
            &self.controls.bank.read(),
            self.cue(),
            frame.orbit,
            frame.note as u8,
        )
    }

    fn arm_scene(&mut self, slot: usize) {
        self.armed = Some(slot);
        self.armed_from = Some(Box::new(self.sound()));
    }

    fn disarm(&mut self) {
        self.armed = None;
        self.armed_from = None;
    }

    fn scene_weights(&self, bank: &Bank, p: &Patch, f: &Frame) -> crate::morph::Weights {
        if self.controls.solo_in(bank).is_some() {
            return [0.; SLOTS.len()];
        }
        let mut weights = if f.modulating && f.voices > 0 {
            f.weights
        } else {
            self.controls.scene_weights(bank, p, f.orbit, f.note as u8)
        };
        let total = weights.iter().sum::<f32>().max(1.);
        for w in &mut weights {
            *w /= total;
        }
        weights
    }
    // The oscillator shortcut can edit retrigger directly only for a single route.
    fn oscillator_envelope(&self, osc: usize) -> Option<usize> {
        let targets = self.controls.design.read().amp_routing.targets;
        let mut rows = (0..targets.len()).filter(|&row| targets[row].includes(osc));
        let row = rows.next()?;
        rows.next().is_none().then_some(row)
    }
    fn detail_shares(&self, active: Detail) -> [f32; 2] {
        let target = active.shares();
        let Some((from, start)) = self.accordion else {
            return target;
        };
        let elapsed = start.elapsed().as_secs_f32();
        if elapsed >= pleasant_ui::page_slide::DURATION {
            return target;
        }
        std::array::from_fn(|i| pleasant_ui::page_slide::position(from[i], target[i], elapsed))
    }

    fn orbit_fraction(&self) -> f32 {
        let target = self.orbit_expanded as u8 as f32;
        self.orbit_slide.map_or(target, |(from, start)| {
            pleasant_ui::page_slide::position(from, target, start.elapsed().as_secs_f32())
        })
    }
    fn toggle_orbit(&mut self) {
        self.orbit_slide = Some((self.orbit_fraction(), std::time::Instant::now()));
        self.orbit_expanded = !self.orbit_expanded;
        self.orbit_menu = false;
        self.highlight = None;
        if self.orbit_expanded {
            if self.browser.all_entries().is_empty() {
                self.browser.refresh();
            }
            self.ensure_galaxy_neighbors();
        }
        self.animating.set(true);
    }
    pub(super) fn ensure_galaxy_neighbors(&self) {
        let name = self.controls.setup.read().name.clone();
        self.galaxy
            .borrow_mut()
            .ensure_neighbors(&name, self.browser.all_entries());
    }
    #[cfg(test)]
    pub(super) fn orbit_point_screen(&self, v: [f32; 2]) -> (f32, f32) {
        if self.orbit_expanded {
            self.galaxy
                .borrow()
                .active_camera()
                .project_orbit(WIDE_ORBIT, v, 0.)
                .map_or_else(|| orbit_screen(wide_graph(), v), |p| (p.sx, p.sy))
        } else {
            orbit_screen(ORBIT_GRAPH, v)
        }
    }
    fn orbit_graph(&self) -> Rect {
        if self.orbit_expanded {
            wide_graph()
        } else {
            ORBIT_GRAPH
        }
    }
    fn orbit_field(&self, key: usize) -> Rect {
        if !self.orbit_expanded {
            return orbit_control(key);
        }
        if matches!(key, 196 | 197) {
            let (x, y, w, h) = WIDE_ORBIT;
            return (
                x + w * 0.5 - 105. + 110. * (key - 196) as f32,
                y + h * 0.5 - 18.,
                100.,
                36.,
            );
        }
        let row = ORBIT_OPTIONS.iter().position(|&i| i == key).unwrap();
        (900., 368. + 32. * row as f32, 230., 28.)
    }
    fn hit_at(&self, x: f32, y: f32) -> Option<Hit> {
        self.raw_hit_at(x, y).filter(|&h| !self.state(h).blocked())
    }
    fn raw_hit_at(&self, x: f32, y: f32) -> Option<Hit> {
        if self.capture.is_some() || self.menu.is_some() || self.response.is_some() {
            return None;
        }
        if !self.back.is_empty() && point_in_rect(x, y, BACK) {
            return Some(Hit::Back);
        }
        if point_in_rect(x, y, INPUTS) {
            return Some(Hit::Inputs);
        }
        if self.orbit_expanded {
            if point_in_rect(x, y, WIDE_ORBIT) {
                if self.orbit_fraction() < 1. {
                    return None;
                }
                if self.source().is_some() {
                    return (196..=197)
                        .find(|&i| point_in_rect(x, y, self.orbit_field(i)))
                        .map(|i| Hit::Value(Value::Knob(i)));
                }
                self.ensure_galaxy_neighbors();
                if !self.record_path {
                    if let Some(idx) = self.galaxy.borrow().hit_neighbor(WIDE_ORBIT, x, y) {
                        return Some(Hit::GalaxyPreset(idx));
                    }
                }
                if self.record_path || self.galaxy.borrow().in_active_field(WIDE_ORBIT, x, y) {
                    return Some(Hit::OrbitPad);
                }
                return Some(Hit::GalaxySpace);
            }
            if point_in_rect(x, y, ORBIT_HIT) {
                if point_in_rect(x, y, WIDE_PER_VOICE) {
                    return Some(Hit::OrbitButton(7));
                }
                if point_in_rect(x, y, WIDE_CLOSE_LOOP) {
                    return Some(Hit::OrbitButton(6));
                }
                if point_in_rect(x, y, WIDE_RESET) {
                    return Some(Hit::OrbitButton(3));
                }
                if let Some(i) =
                    (0..ORBIT_MOTION_SOURCES.len()).find(|&i| point_in_rect(x, y, orbit_motion_chip(i, true)))
                {
                    return Some(Hit::Source(ORBIT_MOTION_SOURCES[i]));
                }
                return ORBIT_OPTIONS
                    .into_iter()
                    .find(|&i| point_in_rect(x, y, self.orbit_field(i)))
                    .map(|i| Hit::Value(Value::Knob(i)));
            }
            if point_in_rect(x, y, panel_button(2)) {
                return None;
            }
        } else if self.orbit_fraction() > 0. && point_in_rect(x, y, WIDE_ORBIT) {
            return None;
        }
        if self.orbit_menu && point_in_rect(x, y, ORBIT_MENU) {
            if point_in_rect(x, y, panel_button(3)) {
                return Some(Hit::OrbitButton(3));
            }
            if point_in_rect(x, y, panel_button(7)) {
                return Some(Hit::OrbitButton(7));
            }
            if point_in_rect(x, y, panel_button(8)) {
                return Some(Hit::OrbitButton(6));
            }
            if let Some(i) =
                (0..ORBIT_MOTION_SOURCES.len()).find(|&i| point_in_rect(x, y, orbit_motion_chip(i, false)))
            {
                return Some(Hit::Source(ORBIT_MOTION_SOURCES[i]));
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
        if self.page != Page::Library && point_in_rect(x, y, MOD_STRIP) {
            for open in [false, true] {
                if point_in_rect(x, y, rail_tab(open)) {
                    return Some(Hit::Rail(open));
                }
            }
            if self.inspector.open {
                return self.inspector_hit(x, y);
            }
        }
        if let Some(active) = self.page.detail() {
            let shares = self.detail_shares(active);
            if shares != active.shares() && point_in_rect(x, y, OSC_DETAIL) {
                // Only folded tabs are live while the controls are sliding.
                let osc = self.page.overview_osc()?;
                return DETAILS
                    .into_iter()
                    .find(|&panel| {
                        panel != active
                            && shares[panel as usize] < 0.08
                            && point_in_rect(x, y, panel.animated_rect(shares))
                    })
                    .map(|panel| Hit::Page(panel.page(osc)));
            }
        }
        if let Page::Oscillators(osc @ 0..=2) = self.page {
            if self.engines()[osc] == Kind::Table {
                if let Some(hit) = self.frame_action_at(osc, x, y) {
                    return Some(hit);
                }
                if point_in_rect(x, y, FRAME_STRIP) {
                    return Some(Hit::Frame(frame_index(x, self.frame_count(osc))));
                }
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
                return Some(Hit::Page(if home == Page::Oscillators(0) {
                    self.page
                        .overview_osc()
                        .map_or(self.last_overview, Page::Oscillators)
                } else {
                    home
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
            if self.shaper_expanded {
                return insert_parameter(crate::effects::SHAPER, EQ_ROW, x, y)
                    .or_else(|| hit_for(self.page, self.engines(), self.armed, x, y));
            }
            return insert_hit(self.controls.view_design().order, self.rack_first, x, y);
        }
        if self.page.inputs() && point_in_rect(x, y, MOTION_PANEL) {
            return self.audio_input_hit(x, y);
        }
        if self.page == Page::Paths && point_in_rect(x, y, PATH_SIGNAL) {
            if let Some(hit) = self.signal_hit(x, y) {
                return Some(hit);
            }
        }
        let engines = self.engines();
        let view = self.view_state();
        if let Page::Oscillators(j) = self.page {
            if engines[j].player() && point_in_rect(x, y, sample_wave_rect(view.cloud[j])) {
                return Some(Hit::Value(Value::Knob(self.sample_marker(j, x, y))));
            }
        }
        if self.page == Page::Filters && self.source().is_some() {
            let exp = view.expanded_filter;
            if point_in_rect(x, y, filter_mod_overlay(exp, exp, false)) {
                return Some(Hit::Value(Value::Knob(FILTER_KEYS[exp])));
            }
            if point_in_rect(x, y, filter_mod_overlay(exp, exp, true)) {
                return Some(Hit::Value(Value::Knob(FILTER_KEYS[exp] + 1)));
            }
        }
        if let Some(j) = self.page_gesture().filter(|_| point_in_rect(x, y, MOTION_PANEL)) {
            use crate::studio::ExpressionMode;
            let row = gesture_row_index(EXPRESSION_SOURCES[j]);
            let mode = self.controls.design.read().gestures[j].mode;
            let over = |r| point_in_rect(x, y, r);
            if mode != ExpressionMode::Direct {
                if over(gesture_rise_btn(row)) {
                    return Some(Hit::GestureRise);
                }
                if over(gesture_persist_btn(row)) {
                    return Some(Hit::GesturePersist);
                }
            }
            if mode == ExpressionMode::Formula && over(gesture_formula_btn(row)) {
                return Some(Hit::Generator(4));
            }
            if mode == ExpressionMode::Shaped {
                for (r, h) in [
                    (gesture_recipe_btn(row), Hit::GestureRecipe),
                    (gesture_driver_btn(row), Hit::GestureDriver),
                    (gesture_combine_btn(row), Hit::GestureCombine),
                    (gesture_bar(row, 0), Hit::GestureBar(0)),
                    (gesture_bar(row, 1), Hit::GestureBar(1)),
                    (gesture_bar(row, 2), Hit::GestureBar(2)),
                ] {
                    if over(r) {
                        return Some(h);
                    }
                }
            }
        }
        let hit = hit_for_view(self.page, engines, view, self.armed, x, y);
        match hit {
            Some(Hit::Retrigger(osc)) if matches!(self.page, Page::Oscillators(_)) => {
                return Some(
                    self.oscillator_envelope(osc)
                        .map_or(Hit::Page(Page::Motion(AMP_SOURCES[0])), Hit::Retrigger),
                );
            }
            Some(Hit::Cue(LIVE)) if self.controls.solo().is_some() => return None,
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
        if let Some(h @ Hit::Offset(target, _)) = hit {
            if self.source().is_some() && !self.state(h).blocked() {
                return Some(Hit::Value(Value::Knob(target.key())));
            }
        }
        if let Some(Hit::Value(Value::Knob(key))) = hit {
            if self.source().is_some() {
                if let Some(pad) = pads::Pad::find(self.page, self.engines(), view, key) {
                    return Some(Hit::Value(Value::Knob(pad.axis(y))));
                }
            }
        }
        if self.source().is_none() {
            let env = match (self.page, hit) {
                (Page::Motion(_), Some(Hit::Source(s))) => AMP_SOURCES
                    .iter()
                    .position(|&src| src == s)
                    .filter(|&row| point_in_rect(x, y, env_plot(row)))
                    .map(|row| (ADSR[row], env_plot(row))),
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
            Page::Motion(s) => EXPRESSION_SOURCES.iter().position(|&id| id == s),
            _ => None,
        }
    }
    fn page_gesture_row(&self) -> Option<usize> {
        match self.page {
            Page::Motion(s) => EXPRESSION_ORDER.iter().position(|&id| id == s),
            _ => None,
        }
    }
    fn expression_row_y(&self) -> f32 {
        if let Some(row) = self.page_gesture_row() {
            gesture_row(row, row).1
        } else {
            let row = 2 + self.generator();
            macro_row(row, row).1
        }
    }
    fn hovered(&self) -> Option<Hit> {
        self.hover.and_then(|(x, y)| self.hit_at(x, y))
    }
    // Vizia normally moves keyboard focus before dispatching Tab. Intercept
    // plain Tab and Option/Alt taps in this single-surface editor even while
    // focus still sits on the root entity.
    fn listen_for_tab(cx: &mut Context) {
        cx.add_listener(|ui: &mut Surface, cx, event| {
            event.map(|window: &WindowEvent, meta| {
                if matches!(window, WindowEvent::KeyDown(..) | WindowEvent::KeyUp(..)) {
                    let chord = cx
                        .modifiers()
                        .contains(Modifiers::CTRL | Modifiers::ALT | Modifiers::LOGO);
                    if chord && !ui.invader_chord.get() {
                        ui.invader_chord.set(true);
                        ui.invader.borrow_mut().trigger();
                        cx.needs_redraw();
                    } else if !chord {
                        ui.invader_chord.set(false);
                    }
                }
                if matches!(
                    window,
                    WindowEvent::KeyDown(Code::Tab | Code::AltLeft | Code::AltRight, _)
                        | WindowEvent::KeyUp(Code::Tab | Code::AltLeft | Code::AltRight, _)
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
        let window_rect = (
            (bounds.0 - d.ox) / d.s,
            (bounds.1 - d.oy) / d.s,
            bounds.2 / d.s,
            bounds.3 / d.s,
        );
        d.hover = self.hover;
        let mut frame = *self.monitor.frame.read();
        // Audio can run with the editor closed, then stop before the editor
        // reopens. Use the same published interval the Capture action reads.
        for (bus, history) in self.monitor.histories.read().iter().enumerate() {
            if let Some(history) = history {
                frame.input_seconds[bus] = history.seconds();
            }
        }
        let patch = self.display_patch(&frame);
        if frame.voices == 0 {
            if frame.effects.tail {
                frame.values[..FX].copy_from_slice(&patch.knobs[..FX]);
                frame.values[GLIDE..FX_EXT].copy_from_slice(&patch.knobs[GLIDE..FX_EXT]);
                frame.values[FX_END..].copy_from_slice(&patch.knobs[FX_END..]);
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
        d.with_readable_style(label, |d| {
            self.paint(d, &patch, &frame, appearance, window_rect)
        });
        self.paint_state.take();
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        if matches!(self.drag, Some(events::Drag::Wheel(0))) {
            self.play_wheel(0, 0.5);
        }
        self.controls.set_solo(None);
        self.monitor
            .sc_listen
            .store(false, std::sync::atomic::Ordering::Relaxed);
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
            let wheel_gui = gui.clone();
            let keyboard = Rc::new(PlayableKeyboard::new(monitor.keyboard.clone(), move || {
                gui.request_process()
            }));
            let watch = pleasant_ui::param::ParameterWatch::new(controls.clone());
            let shared = monitor.clone();
            let last = Cell::new(false);
            let previous_learn = Cell::new(0);
            let last_inputs = Cell::new((false, false, [0.; 2]));
            let last_chord = Cell::new(crate::chord::Bracket::default());
            let mut surface = Surface::new(controls.clone(), monitor.clone(), keyboard.clone());
            surface.wake = Box::new(move || wheel_gui.request_process());
            let wheels = Cell::new([0.5, 0.]);
            let animating = surface.animating.clone();
            let invader = surface.invader.clone();
            let invader_chord = surface.invader_chord.clone();
            surface
                .build(cx, |cx| {
                    Surface::listen_for_tab(cx);
                    start_frame_timer(cx, pleasant_ui::FRAME_INTERVAL, move |cx| {
                        let chord = cx
                            .modifiers()
                            .contains(Modifiers::CTRL | Modifiers::ALT | Modifiers::LOGO);
                        if chord && !invader_chord.get() {
                            invader_chord.set(true);
                            invader.borrow_mut().trigger();
                        } else if !chord {
                            invader_chord.set(false);
                        }
                        let invader_spawned = invader.borrow_mut().tick_idle();
                        let invader_busy = invader_spawned || invader.borrow().is_active();
                        let busy = {
                            let frame = shared.frame.read();
                            let inputs = (
                                frame.has_main_input,
                                frame.has_aux_input,
                                frame.input_seconds,
                            );
                            wheels.replace(frame.wheels) != frame.wheels
                                || last_inputs.replace(inputs) != inputs
                                || frame.input_recent
                                || frame.input_peaks.iter().flatten().any(|&peak| peak > 1e-5)
                                || frame.voices > 0
                                || last_chord.replace(frame.chord) != frame.chord
                                || frame.effects.tail
                                || frame.moving
                                || frame.peak != [0.; 2]
                                || invader_busy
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
