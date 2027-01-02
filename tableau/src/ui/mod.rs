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
const fn piano(bounds: Rect) -> Piano {
    Piano::new(bounds, 21, 108)
}

#[cfg(test)]
const PIANO: Piano = piano(KEYS);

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum RackDetail {
    Vocoder,
    Shaper,
    DelayPreEq,
    ReverbPreEq,
}

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct OrbitPanels {
    pub presets: bool,
    pub motion: bool,
    pub biospheres: bool,
    pub clear: bool,
    pub load_parts: bool,
    pub atlas: bool,
}

impl OrbitPanels {
    fn sky_bounds(self, browsing: bool) -> Rect {
        if !browsing || self.clear {
            return WIDE_ORBIT;
        }
        let left = if self.presets {
            ORBIT_PRESET_DRAWER.0 + ORBIT_PRESET_DRAWER.2 + 12.
        } else {
            WIDE_ORBIT.0
        };
        (left, WIDE_ORBIT.1, SIDE.0 - 12. - left, WIDE_ORBIT.3)
    }

    fn clear_button(self, browsing: bool) -> Rect {
        let (x, _, w, _) = self.sky_bounds(browsing);
        let (_, y, width, height) = ORBIT_CLEAR_SKY_BTN;
        (x + w - width, y, width, height)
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
    record_start: Option<std::time::Instant>,
    record_samples: Vec<(f32, [f32; 2])>,
    orbit_manual_override: bool,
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
    input_pages: [Option<usize>; 2],
    input_cable: Option<Rect>,
    slide: Option<(Page, std::time::Instant)>,
    animating: Rc<Cell<bool>>,
    started: std::time::Instant,
    scene_swap: std::cell::RefCell<Option<paint::SceneSwap>>,
    scene_swap_seq: Cell<u64>,
    rack_motion: Cell<Option<paint::RackMotion>>,
    rack_scroll: f32,
    rack_open: [bool; UNITS],
    rack_detail: Option<RackDetail>,
    expanded_filter: usize,
    filter_loop_open: Option<bool>,
    eq_transition: Option<std::time::Instant>,
    measurer: library::SceneMeasurer,
    filtered: bool,
    orbit_menu: bool,
    orbit_tracking: bool,
    orbit_expanded: bool,
    orbit_panels: OrbitPanels,
    #[cfg(all(test, target_os = "macos"))]
    orbit_study: Option<paint::galaxy::study::View>,
    orbit_slide: Option<(f32, std::time::Instant)>,
    galaxy: std::cell::RefCell<paint::GalaxyState>,
    invader: Rc<std::cell::RefCell<paint::Invader>>,
    invader_chord: Rc<Cell<bool>>,
    audition_until: Rc<Cell<Option<std::time::Instant>>>,
    group_menu: bool,
    tab_down: bool,
    alt_down: bool,
    alt_tap: bool,
    matrix: matrix::State,
    confirm_clear: bool,
    rename: Option<SceneRename>,
    hover: Option<(f32, f32)>,
    drag: Option<events::Drag>,
    drag_axis: events::AxisLock,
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
            record_start: None,
            record_samples: Vec::new(),
            orbit_manual_override: false,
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
            input_pages: [None; 2],
            input_cable: None,
            slide: None,
            animating: Default::default(),
            started: std::time::Instant::now(),
            scene_swap: Default::default(),
            scene_swap_seq: Cell::new(0),
            rack_motion: Default::default(),
            rack_scroll: 0.,
            rack_open: [false; UNITS],
            rack_detail: None,
            expanded_filter: 0,
            filter_loop_open: None,
            eq_transition: None,
            measurer: Default::default(),
            filtered: false,
            orbit_menu: false,
            orbit_tracking: false,
            orbit_expanded: false,
            orbit_panels: OrbitPanels::default(),
            #[cfg(all(test, target_os = "macos"))]
            orbit_study: None,
            orbit_slide: None,
            galaxy: Default::default(),
            invader: Default::default(),
            invader_chord: Default::default(),
            audition_until: Default::default(),
            group_menu: false,
            tab_down: false,
            alt_down: false,
            alt_tap: false,
            matrix: Default::default(),
            confirm_clear: false,
            rename: None,
            hover: None,
            drag: None,
            drag_axis: events::AxisLock::default(),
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
    fn filter_loop_visible(&self, p: &Patch) -> bool {
        self.filter_loop_open.unwrap_or_else(|| self.filter_loop_needed(p))
    }
    fn filter_loop_needed(&self, p: &Patch) -> bool {
        (0..FILTERS).any(|j| availability::feedback(&p.knobs, j))
            || (0..FILTERS)
                .any(|j| p.depth.iter().any(|row| row[FILTER_TONES[j] + 4].abs() > 1e-5))
            || self.highlight.is_some()
                && matches!(self.inspector.target, Value::Knob(170..=173))
    }
    fn view_state(&self) -> ViewState {
        let p = self.sound();
        ViewState {
            expanded_filter: self.expanded_filter,
            loop_open: self.filter_loop_visible(&p),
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
    pub(super) fn pre_eq_expanded(&self) -> Option<EqBus> {
        match self.rack_detail {
            Some(RackDetail::DelayPreEq) => Some(EqBus::DelayPre),
            Some(RackDetail::ReverbPreEq) => Some(EqBus::ReverbPre),
            _ => None,
        }
    }
    fn rack_expanded(&self) -> bool {
        self.rack_detail.is_some()
    }
    pub(super) fn poll_measurements(&mut self) -> bool {
        let mut updated = false;
        while let Some(measured) = self.measurer.try_recv() {
            self.browser.apply_measurement(measured);
            updated = true;
        }
        if updated {
            self.ensure_galaxy_neighbors();
        }
        updated
    }

    pub(super) fn rack_unit_modulated(
        p: &Patch,
        design: &crate::modulation::Design,
        u: usize,
    ) -> bool {
        let base = effect(u);
        let active_mod = |key: usize| {
            (0..SOURCES.len()).any(|s| {
                p.depth[s][key].abs() > 1e-5
                    && (design.modifiers.get(s, key) & crate::modulation::MUTE) == 0
            })
        };
        if (0..STRIDE).any(|col| active_mod(base + col)) {
            return true;
        }
        u == crate::effects::SHAPER && (SHAPE..SHAPE + 9).any(active_mod)
    }

    pub(super) fn rack_unit_can_expand(
        &self,
        p: &Patch,
        design: &crate::modulation::Design,
        u: usize,
    ) -> bool {
        let bypassed = p.knobs[effect(u) + crate::effects::POWER] <= 0.001;
        !bypassed || Self::rack_unit_modulated(p, design, u)
    }

    pub(super) fn effective_rack_open(&self) -> [bool; UNITS] {
        let p = self.sound();
        let design = self.controls.view_design();
        std::array::from_fn(|u| self.rack_open[u] && self.rack_unit_can_expand(&p, &design, u))
    }

    pub(super) fn rack_layout(&self) -> RackLayout {
        RackLayout::build(self.controls.view_design().order, self.effective_rack_open())
    }

    pub(super) fn clamp_rack_scroll(&mut self) {
        let layout = self.rack_layout();
        self.rack_scroll = layout.clamp_scroll(self.rack_scroll);
    }

    pub(super) fn toggle_rack_unit(&mut self, unit: usize) {
        let p = self.sound();
        let design = self.controls.view_design();
        if !self.rack_unit_can_expand(&p, &design, unit) {
            self.rack_open[unit] = false;
            self.clamp_rack_scroll();
            return;
        }
        let next = !self.rack_open[unit];
        self.rack_open[unit] = next;
        self.rack_motion.set(None);
        let layout = self.rack_layout();
        if next {
            let slot = design.order.slot(unit);
            self.rack_scroll = layout.ensure_visible(self.rack_scroll, slot);
        } else {
            self.rack_scroll = layout.clamp_scroll(self.rack_scroll);
        }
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

    pub(super) fn orbit_latch(&self) -> bool {
        *self.controls.orbit_latch.read()
    }

    pub(super) fn set_orbit_latch(&self, on: bool) {
        *self.controls.orbit_latch.write() = on;
    }

    fn key_bounds(&self) -> Rect {
        if self.orbit_expanded {
            (WIDE_ORBIT.0, KEYS.1, WIDE_ORBIT.2, KEYS.3)
        } else {
            KEYS
        }
    }

    fn orbit_fraction(&self) -> f32 {
        let target = self.orbit_expanded as u8 as f32;
        self.orbit_slide.map_or(target, |(from, start)| {
            pleasant_ui::page_slide::position(from, target, start.elapsed().as_secs_f32())
        })
    }
    fn toggle_orbit(&mut self) {
        if self.orbit_expanded {
            let target = if self.previous == Page::Orbit {
                Page::Oscillators(self.last_osc)
            } else {
                self.previous
            };
            self.open_page(target);
        } else {
            self.open_page(Page::Orbit);
        }
    }
    pub(super) fn enter_orbit(&mut self, open_presets: Option<bool>) {
        if !self.orbit_expanded {
            self.orbit_slide = Some((self.orbit_fraction(), std::time::Instant::now()));
            self.orbit_expanded = true;
        }
        if self.controls.solo().is_some() {
            self.set_atlas_mode(false);
        }
        if let Some(open) = open_presets {
            self.orbit_panels.clear = false;
            self.orbit_panels.presets = open;
        }
        self.orbit_menu = false;
        self.highlight = None;
        if self.browser.all_entries().is_empty() {
            self.browser.refresh();
        }
        self.ensure_galaxy_neighbors();
        self.animating.set(true);
    }
    pub(super) fn leave_orbit(&mut self) {
        if self.orbit_expanded {
            self.orbit_slide = Some((self.orbit_fraction(), std::time::Instant::now()));
            self.orbit_expanded = false;
            self.orbit_panels.biospheres = false;
            self.orbit_panels.presets = false;
            self.orbit_panels.motion = false;
            self.orbit_panels.clear = false;
            self.orbit_menu = false;
            self.browser.searching = false;
            self.browser.naming = None;
            self.highlight = None;
            self.animating.set(true);
        }
    }
    pub(super) fn orbit_has_playback(&self) -> bool {
        let pad = self.controls.design.read().pad;
        pad.count >= 2 && crate::studio::pick(self.sound().knobs[199], 6) != 0
    }

    pub(super) fn set_orbit_manual(&self, xy: Option<[f32; 2]>) {
        *self.monitor.orbit_manual.write() = xy;
    }

    pub(super) fn set_atlas_mode(&mut self, atlas: bool) {
        self.orbit_menu = false;
        if atlas {
            self.controls.set_solo(None);
            self.orbit_panels.biospheres = false;
            self.orbit_panels.motion = false;
        }
        if self.orbit_panels.atlas != atlas {
            self.orbit_panels.atlas = atlas;
            self.galaxy.borrow_mut().start_atlas_transition(atlas);
            self.ensure_galaxy_neighbors();
            self.animating.set(true);
        }
    }

    pub(super) fn active_bank_index(&self) -> usize {
        self.browser
            .banks
            .iter()
            .position(|b| *b == self.browser.bank)
            .unwrap_or(0)
    }

    pub(super) fn ensure_galaxy_neighbors(&self) {
        self.galaxy
            .borrow_mut()
            .ensure_catalog(&self.controls.setup.read().name, &self.browser);
    }

    fn browsing_galaxy(&self) -> bool {
        if !self.orbit_expanded
            || self.orbit_panels.atlas
            || self.browser.bank == library::PresetBank::All
        {
            return false;
        }
        self.ensure_galaxy_neighbors();
        self.galaxy.borrow().outside_bank
    }

    fn compact_orbit(&self) -> bool {
        !self.orbit_expanded || self.browsing_galaxy()
    }

    fn show_current_solar_system(&mut self) {
        self.ensure_galaxy_neighbors();
        let galaxy = self.galaxy.borrow();
        if galaxy.outside_bank {
            let home = galaxy.patch_bank.as_ref();
            let index = self.browser.banks.iter().position(|b| Some(b) == home && *b != self.browser.bank);
            self.browser.choose_bank(index.unwrap_or(0));
        }
        drop(galaxy);
        self.set_atlas_mode(false);
        self.ensure_galaxy_neighbors();
    }

    #[cfg(test)]
    pub(super) fn orbit_point_screen(&self, v: [f32; 2]) -> (f32, f32) {
        if !self.compact_orbit() {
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
        if !self.compact_orbit() {
            wide_graph()
        } else {
            ORBIT_GRAPH
        }
    }
    fn orbit_field(&self, key: usize) -> Rect {
        if self.compact_orbit() {
            return orbit_control(key);
        }
        match key {
            196 | 197 => {
                let (x, y, w, h) = WIDE_ORBIT;
                (
                    x + w * 0.5 - 105. + 110. * (key - 196) as f32,
                    y + h * 0.5 - 18.,
                    100.,
                    36.,
                )
            }
            199 => DOCK_PLAYBACK_SEL,
            200 => DOCK_SPEED_SEL,
            209 => DOCK_JITTER_BAR,
            201 => DOCK_OFFSET_BAR,
            _ => orbit_control(key),
        }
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
        if self.orbit_expanded && y >= WIDE_ORBIT.1 + WIDE_ORBIT.3 && y <= KEYS.1 + KEYS.3 {
            // Suppress the old wheel labels even in the gap above the wide keyboard.
            return point_in_rect(x, y, self.key_bounds()).then_some(Hit::Piano);
        }
        let in_orbit = self.orbit_expanded && point_in_rect(x, y, WIDE_ORBIT);
        if in_orbit && self.orbit_fraction() < 1. {
            return None;
        }
        let browsing = in_orbit && self.browsing_galaxy();
        // Let the docked patch use the editor's existing Scenes and Orbit targets.
        let in_panel = browsing
            && !self.orbit_panels.clear
            && (point_in_rect(x, y, SIDE) || self.orbit_menu && point_in_rect(x, y, ORBIT_MENU));
        if in_panel && self.armed.is_none() && self.controls.solo().is_none() && y < row(0).1 {
            return point_in_rect(x, y, CANCEL).then_some(Hit::Cue(LIVE));
        }
        if in_orbit && !in_panel {
            let panels = self.orbit_panels;
            let solo = self.controls.solo();
            if !panels.clear {
                for (rect, target) in [
                    (ORBIT_BANK_SELECTOR, Hit::PresetBank),
                    (ORBIT_VIEW_SOLAR, Hit::OrbitView(false)),
                    (ORBIT_VIEW_GALAXY, Hit::OrbitView(true)),
                ] {
                    if point_in_rect(x, y, rect) {
                        return Some(target);
                    }
                }
                if point_in_rect(x, y, ORBIT_VIEW_HUD) {
                    return None;
                }
            }
            if solo.is_some() && !browsing {
                if point_in_rect(x, y, ORBIT_EXIT_SOLO) {
                    return Some(Hit::Cancel);
                }
                if point_in_rect(x, y, ORBIT_BIOSPHERES) {
                    return Some(Hit::OrbitTogglePanel(OrbitPanel::Biospheres));
                }
                if panels.biospheres && point_in_rect(x, y, BIOSPHERE_LIST) {
                    return crate::biosphere::Biosphere::ALL
                        .into_iter()
                        .enumerate()
                        .find(|(i, _)| point_in_rect(x, y, biosphere_choice(*i)))
                        .map(|(_, family)| Hit::Biosphere(family));
                }
            } else {
                if point_in_rect(x, y, panels.clear_button(browsing)) {
                    return Some(Hit::OrbitClearSky);
                }
                if !browsing && !panels.clear && point_in_rect(x, y, ORBIT_LIVE_BUTTON) {
                    return Some(Hit::Cue(LIVE));
                }
            }
            if self.orbit_panels.presets && point_in_rect(x, y, ORBIT_PRESET_DRAWER) {
                if point_in_rect(x, y, ORBIT_PRESET_COLLAPSE) {
                    return Some(Hit::OrbitTogglePanel(OrbitPanel::Presets));
                }
                if self.browser.naming.is_none() && point_in_rect(x, y, ORBIT_SAVE_DIRECT) {
                    return Some(Hit::SaveDirect);
                }
                if point_in_rect(x, y, ORBIT_SAVE) {
                    return Some(Hit::Save);
                }
                if !self.browser.query.is_empty() && point_in_rect(x, y, ORBIT_SEARCH_CLEAR) {
                    return Some(Hit::ClearSearch);
                }
                if point_in_rect(x, y, ORBIT_SEARCH_BOX) {
                    return Some(Hit::Search);
                }
                if point_in_rect(x, y, ORBIT_SORT_BRIGHT) {
                    return Some(Hit::OrbitPresetSort);
                }
                if point_in_rect(x, y, ORBIT_LOAD_PARTS_BTN) {
                    return Some(Hit::OrbitTogglePanel(OrbitPanel::LoadParts));
                }
                if point_in_rect(x, y, ORBIT_FILTER_FAV) {
                    return Some(Hit::FilterFav);
                }
                let lp = self.orbit_panels.load_parts;
                if lp {
                    for i in 0..LOAD_PARTS.len() {
                        if point_in_rect(x, y, orbit_load_part_chip(i)) {
                            return Some(Hit::LoadPart(i));
                        }
                    }
                    if point_in_rect(x, y, ORBIT_LOAD_ALL) {
                        return Some(Hit::LoadAll);
                    }
                    if point_in_rect(x, y, ORBIT_KEEP_TAILS) {
                        return Some(Hit::KeepPatchTails);
                    }
                    for (r, mode) in ORBIT_VOICING {
                        if point_in_rect(x, y, r) {
                            return Some(Hit::Voicing(mode));
                        }
                    }
                }
                let rows = orbit_preset_rows(lp);
                for i in 0..rows {
                    if self.browser.first + i >= self.browser.entries.len() {
                        break;
                    }
                    let row = orbit_preset_row(i, lp);
                    let star = orbit_preset_fav(i, lp);
                    if damage_rect(row, star).is_some_and(|r| point_in_rect(x, y, r)) {
                        return Some(Hit::Damaged(i));
                    }
                    if point_in_rect(x, y, star) {
                        return Some(Hit::Fav(i));
                    }
                    if point_in_rect(x, y, row) {
                        return Some(Hit::Preset(i));
                    }
                }
                return None;
            }
            if browsing {
                let sky = panels.sky_bounds(true);
                let star = self.galaxy.borrow().hit_neighbor(sky, x, y);
                return Some(star.map_or(Hit::GalaxySpace, Hit::GalaxyPreset));
            }
            if solo.is_none() && !panels.clear && !panels.atlas {
                if panels.motion && point_in_rect(x, y, ORBIT_MOTION) {
                    for (r, h) in [
                        (DOCK_JITTER_BAR, Hit::Value(Value::Knob(209))),
                        (DOCK_OFFSET_BAR, Hit::Value(Value::Knob(201))),
                        (DOCK_PER_VOICE, Hit::OrbitButton(7)),
                        (DOCK_CLOSE_LOOP, Hit::OrbitButton(6)),
                        (DOCK_RESET, Hit::OrbitButton(3)),
                    ] {
                        if point_in_rect(x, y, r) {
                            return Some(h);
                        }
                    }
                    return (0..ORBIT_MOTION_SOURCES.len())
                        .find(|&i| point_in_rect(x, y, orbit_motion_chip(i, true)))
                        .map(|i| Hit::Source(ORBIT_MOTION_SOURCES[i]));
                }
                for (r, h) in [
                    (DOCK_LATCH_BTN, Hit::OrbitButton(4)),
                    (DOCK_LATCH_LOCK, Hit::OrbitLock(OrbitLockKind::MouseLatch)),
                    (DOCK_FADE_BAR, Hit::Value(Value::Fade)),
                    (DOCK_REC_BTN, Hit::OrbitButton(0)),
                    (DOCK_PLAY_BTN, Hit::OrbitButton(1)),
                    (DOCK_PLAYBACK_SEL, Hit::Value(Value::Knob(199))),
                    (DOCK_SPEED_SEL, Hit::Value(Value::Knob(200))),
                    (DOCK_MORE_BTN, Hit::OrbitTogglePanel(OrbitPanel::Motion)),
                    (
                        DOCK_ORBIT_LOCK,
                        Hit::OrbitLock(OrbitLockKind::OrbitPlayback),
                    ),
                ] {
                    if point_in_rect(x, y, r) {
                        return Some(h);
                    }
                }
                if point_in_rect(x, y, ORBIT_TRANSPORT) {
                    return None;
                }
            }
            // 5. Full-bleed 3D Galaxy Canvas (Atlas or Solar System)
            self.ensure_galaxy_neighbors();
            if self.orbit_panels.atlas {
                if let Some(idx) = self.galaxy.borrow().hit_atlas_galaxy(WIDE_ORBIT, x, y) {
                    return Some(Hit::AtlasGalaxy(idx));
                }
                return Some(Hit::GalaxySpace);
            }
            if self.record_path && solo.is_none() {
                return Some(Hit::OrbitPad);
            }
            if self.source().is_some() && solo.is_none() {
                if let Some(i) = (196..=197).find(|&i| point_in_rect(x, y, self.orbit_field(i))) {
                    return Some(Hit::Value(Value::Knob(i)));
                }
            }
            let galaxy = self.galaxy.borrow();
            if let Some(hit) = galaxy.targets.hit(x, y, !panels.clear && solo.is_none()) {
                return Some(hit);
            }
            if solo.is_some() || self.source().is_some() {
                return None;
            }
            if let Some(idx) = galaxy.hit_neighbor(WIDE_ORBIT, x, y) {
                return Some(Hit::GalaxyPreset(idx));
            }
            if galaxy.in_active_field(WIDE_ORBIT, x, y) {
                return Some(Hit::OrbitPad);
            }
            return Some(Hit::GalaxySpace);
        }
        if self.orbit_menu && point_in_rect(x, y, ORBIT_MENU) {
            if point_in_rect(x, y, ORBIT_MENU_LOCK) {
                return Some(Hit::OrbitLock(OrbitLockKind::OrbitPlayback));
            }
            if point_in_rect(x, y, ORBIT_MENU_LATCH_LOCK) {
                return Some(Hit::OrbitLock(OrbitLockKind::MouseLatch));
            }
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
        if matches!(self.drag, Some(events::Drag::Route(_))) {
            // During a cable drag the entire row, including its action buttons,
            // belongs to the destination. Normal clicks retain their own actions.
            if let Some(i) = (0..SLOTS.len()).find(|&i| point_in_rect(x, y, row(i))) {
                return Some(Hit::Value(Value::Morph(i)));
            }
        }
        if self.source().is_some() && point_in_rect(x, y, ORBIT_HIT) {
            if let Some(i) = (196..=197).find(|&i| point_in_rect(x, y, orbit_control(i))) {
                return Some(Hit::Value(Value::Knob(i)));
            }
            // Moved planets may overlap. Target the closest occupied one.
            let bank = self.controls.bank.read();
            let pad = self.controls.design.read().pad;
            return pad.nodes.iter().enumerate()
                .filter(|(i, _)| bank.slots[*i].is_some())
                .map(|(i, &v)| {
                    let (px, py) = orbit_screen(ORBIT_GRAPH, v);
                    (i, (x - px).hypot(y - py))
                })
                .filter(|&(_, distance)| distance <= 12.)
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(i, _)| Hit::Value(Value::Morph(i)));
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
                if home == Page::Effects && self.page == home && self.rack_expanded() {
                    return Some(match self.rack_detail {
                        Some(RackDetail::Vocoder) => Hit::VocToggle,
                        Some(RackDetail::DelayPreEq) => Hit::PreEqToggle(EqBus::DelayPre),
                        Some(RackDetail::ReverbPreEq) => Hit::PreEqToggle(EqBus::ReverbPre),
                        _ => Hit::Page(Page::Effects),
                    });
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
            if point_in_rect(x, y, VOC_TOGGLE) {
                return Some(Hit::VocToggle);
            }
            if let Some(bus) = self.pre_eq_expanded() {
                if point_in_rect(x, y, PRE_EQ_CLOSE_BTN) {
                    return Some(Hit::PreEqToggle(bus));
                }
                return self
                    .eq_point_in(bus, EQ_GRAPH, x, y)
                    .map(|k| Hit::EqPoint(bus, k))
                    .or_else(|| eq_row_parameter(bus, EQ_ROW, x, y));
            }
            if self.rack_detail == Some(RackDetail::Vocoder) {
                if point_in_rect(x, y, VOC_ROUTING_BTN) {
                    return Some(Hit::InputAction(InputControl::VocRouting));
                }
                if point_in_rect(x, y, VOC_STEREO_BTN) {
                    return Some(Hit::InputAction(InputControl::VocStereo));
                }
                return insert_parameter(crate::effects::VOCODER, EQ_ROW, x, y);
            }
            if self.rack_detail == Some(RackDetail::Shaper) {
                return insert_parameter(crate::effects::SHAPER, EQ_ROW, x, y)
                    .or_else(|| hit_for(self.page, self.engines(), self.armed, x, y));
            }
            let layout = self.rack_layout();
            let scroll = layout.clamp_scroll(self.rack_scroll);
            return insert_hit_layout(&layout, scroll, x, y);
        }
        if self.page.inputs() && point_in_rect(x, y, MOTION_PANEL) {
            return self.audio_input_hit(x, y);
        }
        if self.page == Page::Paths && point_in_rect(x, y, PATH_SIGNAL) {
            for (slot, bus) in [(0, EqBus::PreFx), (1, EqBus::PostFx)] {
                if let Some(k) = self.eq_point_in(bus, flow_eq_graph(slot), x, y) {
                    return Some(Hit::EqPoint(bus, k));
                }
            }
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
            Some(Hit::Preset(i) | Hit::Fav(i) | Hit::Damaged(i))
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
            if env_index(key).is_some() {
                return Some(Hit::Value(Value::Knob(env_edit_key(&self.sound().knobs, key))));
            }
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
                let knobs = self.sound().knobs;
                let f = self.monitor.frame.read();
                let values = if f.voices == 0 { &knobs } else { &f.values };
                if let Some(j) = plots::envelope_nodes(values, env_edit_key(&knobs, start), r)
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
        self.poll_measurements();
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
        event.map(|_: &library::MeasurementReady, _| {
            if self.poll_measurements() {
                cx.needs_redraw();
            }
        });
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
            let measurer_ready = surface.measurer.ready_flag();
            let invader = surface.invader.clone();
            let invader_chord = surface.invader_chord.clone();
            let audition_until = surface.audition_until.clone();
            surface
                .build(cx, |cx| {
                    Surface::listen_for_tab(cx);
                    start_frame_timer(cx, pleasant_ui::FRAME_INTERVAL, move |cx| {
                        if measurer_ready.swap(false, std::sync::atomic::Ordering::AcqRel) {
                            cx.emit(library::MeasurementReady);
                        }
                        if let Some(deadline) = audition_until.get() {
                            if std::time::Instant::now() >= deadline {
                                audition_until.set(None);
                                shared.keyboard.audition(None);
                            }
                        }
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
