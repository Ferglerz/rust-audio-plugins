use super::*;
use crate::{
    performance::{Mode, Scale},
    program::{self, Program},
};
use nih_plug::prelude::FloatParam;
use pleasant_ui::param;
use std::{
    collections::{BTreeMap, HashSet},
    fs,
    path::{Path, PathBuf},
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Serialize, Deserialize)]
pub(super) struct PresetMeta {
    pub tags: Vec<String>,
    pub fav: bool,
}

#[derive(Clone)]
pub(super) enum PresetSource {
    File(PathBuf),
    Shipped(usize),
}

#[derive(Clone)]
pub(super) struct PresetEntry {
    pub name: String,
    pub source: PresetSource,
    pub tags: u16,
    pub fav: bool,
}

pub(super) struct Browser {
    pub load_parts: u8,
    pub filter_tags: u16,
    pub fav_only: bool,
    pub match_all: bool,
    pub query: String,
    pub searching: bool,
    pub target: usize,
    pub catalog: BTreeMap<String, PresetMeta>,
    pub entries: Vec<PresetEntry>,
    pub total: usize,
    pub first: usize,
    pub tag_target: Option<String>,
    pub naming: Option<String>,
    pub status: Option<&'static str>,
}

impl Default for Browser {
    fn default() -> Self {
        Self {
            load_parts: LOAD_ALL,
            filter_tags: 0,
            fav_only: false,
            match_all: false,
            query: String::new(),
            searching: false,
            target: 0,
            catalog: BTreeMap::new(),
            entries: Vec::new(),
            total: 0,
            first: 0,
            tag_target: None,
            naming: None,
            status: None,
        }
    }
}

impl Browser {
    pub fn meta_for(&self, name: &str) -> (u16, bool) {
        if let Some(meta) = self.catalog.get(name) {
            let refs: Vec<&str> = meta.tags.iter().map(String::as_str).collect();
            (program::tag_mask(&refs), meta.fav)
        } else {
            (program::shipped_tags(name), false)
        }
    }

    pub fn refresh(&mut self) {
        let dir = program::directory();
        self.refresh_in(dir.as_deref());
    }

    pub(super) fn refresh_in(&mut self, dir: Option<&Path>) {
        if let Some(path) = dir {
            if let Ok(bytes) = fs::read(path.join(".tableau-index.json")) {
                if let Ok(cat) = serde_json::from_slice::<BTreeMap<String, PresetMeta>>(&bytes) {
                    self.catalog = cat;
                } else if let Ok(legacy) =
                    serde_json::from_slice::<BTreeMap<PathBuf, (usize, bool)>>(&bytes)
                {
                    let mut migrated = BTreeMap::new();
                    for (p, (cat, fav)) in legacy {
                        let stem = p
                            .file_stem()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .into_owned();
                        if stem.is_empty() {
                            continue;
                        }
                        let mut tags = Vec::new();
                        if (2..=7).contains(&cat) {
                            tags.push(program::TAGS[cat - 2].to_owned());
                        }
                        migrated.insert(stem, PresetMeta { tags, fav });
                    }
                    self.catalog = migrated;
                }
            }
        }
        let disk_paths = match dir {
            Some(p) => match program::list(p) {
                Ok(list) => list,
                Err(message) => {
                    self.status = Some(message);
                    Vec::new()
                }
            },
            None => Vec::new(),
        };
        let mut disk_stems = HashSet::new();
        let mut all = Vec::with_capacity(disk_paths.len() + program::SHIPPED.len());
        for path in disk_paths {
            let name = path
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            disk_stems.insert(name.to_lowercase());
            let (tags, fav) = self.meta_for(&name);
            all.push(PresetEntry {
                name,
                source: PresetSource::File(path),
                tags,
                fav,
            });
        }
        for (idx, shipped) in program::SHIPPED.iter().enumerate() {
            if !disk_stems.contains(&shipped.name.to_lowercase()) {
                let (tags, fav) = self.meta_for(shipped.name);
                all.push(PresetEntry {
                    name: shipped.name.to_owned(),
                    source: PresetSource::Shipped(idx),
                    tags,
                    fav,
                });
            }
        }
        all.sort_by_cached_key(|e| e.name.to_lowercase());
        self.total = all.len();
        let q = self.query.trim().to_lowercase();
        let filter = self.filter_tags;
        let fav_only = self.fav_only;
        let match_all = self.match_all;
        all.retain(|e| {
            if fav_only && !e.fav {
                return false;
            }
            if filter != 0 {
                let tag_ok = if match_all {
                    (e.tags & filter) == filter
                } else {
                    (e.tags & filter) != 0
                };
                if !tag_ok {
                    return false;
                }
            }
            if !q.is_empty() {
                let name_hit = e.name.to_lowercase().contains(&q);
                let tag_hit = program::TAGS
                    .iter()
                    .enumerate()
                    .any(|(i, t)| (e.tags & (1 << i)) != 0 && t.to_lowercase().contains(&q));
                if !name_hit && !tag_hit {
                    return false;
                }
            }
            true
        });
        self.entries = all;
        self.first = self
            .first
            .min(self.entries.len().saturating_sub(PRESET_ROWS));
    }

    fn persist_index(&mut self, dir: &Path) -> bool {
        let save = || -> std::io::Result<()> {
            fs::create_dir_all(dir)?;
            let tmp = dir.join(".tableau-index.tmp");
            fs::write(&tmp, serde_json::to_vec(&self.catalog)?)?;
            fs::rename(tmp, dir.join(".tableau-index.json"))
        };
        if save().is_err() {
            self.status = Some("Index unavailable");
            false
        } else {
            true
        }
    }

    pub(super) fn toggle_fav_in(&mut self, dir: Option<&Path>, index: usize) {
        let Some(name) = self.entries.get(self.first + index).map(|e| e.name.clone()) else {
            return;
        };
        let (tags, fav) = self.meta_for(&name);
        let entry = self.catalog.entry(name).or_insert_with(|| PresetMeta {
            tags: program::tags_from_mask(tags),
            fav,
        });
        entry.fav = !entry.fav;
        if let Some(d) = dir {
            if !self.persist_index(d) {
                return;
            }
        }
        self.refresh_in(dir);
    }

    pub(super) fn toggle_tag_in(&mut self, dir: Option<&Path>, name: &str, bit: usize) {
        if bit >= program::TAGS.len() {
            return;
        }
        let (tags, fav) = self.meta_for(name);
        let next_mask = tags ^ (1 << bit);
        let entry = self
            .catalog
            .entry(name.to_owned())
            .or_insert_with(|| PresetMeta {
                tags: program::tags_from_mask(tags),
                fav,
            });
        entry.tags = program::tags_from_mask(next_mask);
        if let Some(d) = dir {
            if !self.persist_index(d) {
                return;
            }
        }
        self.refresh_in(dir);
    }
}

impl Surface {
    fn restore_program(&mut self, cx: &mut EventContext, p: Program) {
        let c = &self.controls;
        self.write_patch(cx, &p.live);
        let write = |cx: &mut EventContext, d: &FloatParam, n: f32| {
            if d.unmodulated_plain_value() != n {
                param::set_normalized_once(cx, d.as_ptr(), d.preview_normalized(n));
            }
        };
        for (dest, v) in c.connections.iter().zip(p.routes) {
            write(cx, &dest.depth, v.depth);
            for (toggle, on) in [
                (&dest.bypass, v.bypass),
                (&dest.per_note, v.per_note),
                (&dest.bipolar, v.bipolar),
            ] {
                if toggle.unmodulated_plain_value() != on {
                    param::set_normalized_once(cx, toggle.as_ptr(), u8::from(on) as f32);
                }
            }
        }
        for (m, v) in c.morph.iter().zip(p.morph) {
            write(cx, &m.amount, v);
        }
        for (m, v) in c.macros.iter().zip(p.macros) {
            write(cx, &m.amount, v);
        }
        write(cx, &c.fade, p.fade);
        if c.cue.unmodulated_plain_value() != p.cue as i32 {
            param::set_normalized_once(cx, c.cue.as_ptr(), c.cue.preview_normalized(p.cue as i32));
        }
        if c.solo().is_some_and(|i| p.bank.slots[i].is_none()) {
            c.set_solo(None);
        }
        *c.bank.write() = *p.bank;
        *c.library.write() = p.library;
        // Quality belongs to this instance, including across preset loads and undo.
        let mut design = c.design.write();
        let eco = design.eco;
        *design = *p.design;
        design.eco = eco;
        self.assets.inspect = None;
        drop(design);
        *c.setup.write() = p.setup;
        self.armed = None;
        self.selected = None;
        self.confirm_clear = false;
        self.assets.error = None;
        self.browser.status = None;
        self.bank_edited(cx);
    }
    pub(super) fn history_step(&mut self, cx: &mut EventContext, redo: bool) {
        if let Some(p) = self.history.step(redo, Program::capture(&self.controls)) {
            self.restore_program(cx, p);
        }
    }
    pub(super) fn library_action(&mut self, cx: &mut EventContext, h: Hit) {
        match h {
            Hit::Fav(i) => {
                let dir = program::directory();
                self.browser.toggle_fav_in(dir.as_deref(), i);
            }
            Hit::FilterTag(bit) => {
                self.browser.filter_tags ^= 1 << bit;
                self.browser.first = 0;
                self.browser.refresh();
            }
            Hit::FilterFav => {
                self.browser.fav_only = !self.browser.fav_only;
                self.browser.first = 0;
                self.browser.refresh();
            }
            Hit::FilterAll => {
                self.browser.filter_tags = 0;
                self.browser.fav_only = false;
                self.browser.first = 0;
                self.browser.refresh();
            }
            Hit::FilterMode => {
                self.browser.match_all = !self.browser.match_all;
                self.browser.first = 0;
                self.browser.refresh();
            }
            Hit::PresetTag(bit) => {
                let target = self
                    .browser
                    .tag_target
                    .clone()
                    .unwrap_or_else(|| self.controls.setup.read().name.clone());
                let dir = program::directory();
                self.browser.toggle_tag_in(dir.as_deref(), &target, bit);
            }
            Hit::LoadPart(bit) => {
                self.browser.load_parts ^= 1 << bit;
            }
            Hit::LoadAll => {
                self.browser.load_parts = if self.browser.load_parts == LOAD_ALL {
                    0
                } else {
                    LOAD_ALL
                };
            }
            Hit::Search => {
                self.browser.naming = None;
                self.browser.searching = true;
            }
            Hit::ClearSearch => {
                self.browser.query.clear();
                self.browser.first = 0;
                self.browser.refresh();
            }
            Hit::LibraryOption(i) => self.library_option(cx, i),
            Hit::Preset(i) => {
                let Some(entry) = self.browser.entries.get(self.browser.first + i).cloned() else {
                    return;
                };
                let loaded = match entry.source {
                    PresetSource::Shipped(idx) => Ok(Program::shipped(idx)),
                    PresetSource::File(path) => Program::load(&path),
                };
                match loaded {
                    Ok(p) => {
                        if self.browser.load_parts == LOAD_ALL {
                            self.browser.tag_target = None;
                        }
                        self.load_component(cx, p);
                    }
                    Err(error) => self.browser.status = Some(error),
                }
            }
            Hit::Refresh => {
                self.browser.status = None;
                self.browser.refresh();
            }
            Hit::SaveDirect => {
                let name = self.controls.setup.read().name.clone();
                self.save_named(cx, &name);
            }
            Hit::Save => {
                if self.browser.naming.is_some() {
                    self.finish_save(cx);
                } else {
                    self.browser.searching = false;
                    self.browser.status = None;
                    self.browser.naming = Some(String::new());
                }
            }
            Hit::ImportPreset => self.import_preset(cx),
            _ => (),
        }
    }
    fn save_named(&mut self, cx: &mut EventContext, name: &str) {
        let trimmed = name.trim();
        let program = Program::capture(&self.controls);
        match program::directory()
            .ok_or("No home folder")
            .and_then(|p| program.save(&p, trimmed))
        {
            Ok(_path) => {
                self.controls.setup.write().name = trimmed.into();
                self.browser.naming = None;
                self.browser.tag_target = None;
                self.browser.refresh();
                self.browser.first = self
                    .browser
                    .entries
                    .iter()
                    .position(|e| e.name.eq_ignore_ascii_case(trimmed))
                    .unwrap_or(0)
                    .min(self.browser.entries.len().saturating_sub(PRESET_ROWS));
                self.browser.status = Some("Saved");
                self.bank_edited(cx);
            }
            Err(e) => self.browser.status = Some(e),
        }
    }
    fn finish_save(&mut self, cx: &mut EventContext) {
        let Some(name) = self.browser.naming.clone() else {
            return;
        };
        self.save_named(cx, &name);
    }
    fn import_preset(&mut self, cx: &mut EventContext) {
        let result = sources::choose_file(sources::FileKind::Preset).and_then(|file| {
            let Some(path) = file else {
                return Ok(None);
            };
            let program = Program::load(&path)?;
            let name = if program.setup.name.trim().is_empty() {
                path.file_stem()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned()
            } else {
                program.setup.name.trim().to_owned()
            };
            let dir = program::directory().ok_or("No home folder")?;
            program.save(&dir, &name)?;
            Ok(Some((name, program)))
        });
        match result {
            Ok(Some((name, program))) => {
                self.browser.tag_target = None;
                self.browser.refresh();
                self.browser.first = self
                    .browser
                    .entries
                    .iter()
                    .position(|e| e.name.eq_ignore_ascii_case(&name))
                    .unwrap_or(0)
                    .min(self.browser.entries.len().saturating_sub(PRESET_ROWS));
                self.load_component(cx, program);
                self.browser.status = Some("Imported");
            }
            Ok(None) => (),
            Err(e) => self.browser.status = Some(e),
        }
    }
    pub(super) fn play_action(&mut self, cx: &mut EventContext, h: Hit) {
        self.assets.error = None;
        match h {
            Hit::Scale(true) => {
                let result = sources::choose_file(sources::FileKind::Scale).and_then(|file| {
                    let Some(path) = file else {
                        return Ok(None);
                    };
                    if fs::metadata(&path).map_err(|_| "Cannot read scale")?.len() > 128 * 1024 {
                        return Err("Scale too large");
                    }
                    let data = fs::read(path).map_err(|_| "Cannot read scale")?;
                    Scale::parse(&String::from_utf8_lossy(&data)).map(Some)
                });
                match result {
                    Ok(Some(scale)) => self.controls.setup.write().scale = Some(scale),
                    Ok(None) => return,
                    Err(e) => {
                        self.assets.error = Some(e);
                        return;
                    }
                }
            }
            Hit::Scale(false) => self.controls.setup.write().scale = None,
            Hit::Mode(i) => {
                self.controls.setup.write().mode = [Mode::Poly, Mode::Mono, Mode::Legato][i]
            }
            _ => return,
        }
        self.bank_edited(cx);
    }

    // Host parameter changes arrive after the Vizia event. Keep a single
    // before-image per gesture and commit only when an edit actually occurs.
    pub(super) fn input(&mut self, cx: &mut EventContext, e: &WindowEvent, x: f32, y: f32) -> bool {
        let was_editing =
            self.rename.is_some() || self.expression.is_some() || self.browser.naming.is_some();
        let handled = self.input_inner(cx, e, x, y);
        let is_editing =
            self.rename.is_some() || self.expression.is_some() || self.browser.naming.is_some();
        pleasant_ui::value_edit::sync_text_input(cx, was_editing, is_editing);
        handled
    }

    fn input_inner(&mut self, cx: &mut EventContext, e: &WindowEvent, x: f32, y: f32) -> bool {
        // A menu may open while Tab is held. Modal input also consumes key-up.
        if matches!(e, WindowEvent::FocusOut | WindowEvent::KeyUp(Code::Tab, _))
            && (self.menu.is_some() || self.response.is_some())
        {
            self.tab_down = false;
        }
        if self.response.is_some() {
            self.response_input(cx, e, x, y);
            return true;
        }
        if self.menu.is_some() {
            self.menu_input(cx, e, x, y);
            return true;
        }
        // A cable can cross the shared rail's tabs to reach Inspector
        // destinations and Via without releasing the source.
        if matches!(self.drag, Some(events::Drag::Route(_)))
            && matches!(e, WindowEvent::MouseMove(..))
        {
            if let Some(Hit::Rail(open)) = self.hit_at(x, y) {
                self.inspector.show(open);
            }
        }
        if matches!(self.drag, Some(events::Drag::Route(_))) && point_in_rect(x, y, panel_button(2))
        {
            self.orbit_menu = true;
        }
        if self.orbit_menu {
            match e {
                WindowEvent::KeyDown(Code::Escape, _) if self.expression.is_none() => {
                    self.orbit_menu = false;
                    // Let the gesture handler cancel any in-flight cable too.
                    if self.drag.is_none() {
                        return true;
                    }
                }
                WindowEvent::FocusOut => self.orbit_menu = false,
                WindowEvent::MouseDown(_)
                    if !point_in_rect(x, y, ORBIT_MENU)
                        && !point_in_rect(x, y, MOD_STRIP)
                        && !point_in_rect(x, y, panel_button(2)) =>
                {
                    self.orbit_menu = false;
                    if x < 886. && (64. ..652.).contains(&y) {
                        return true;
                    }
                }
                _ => (),
            }
        }
        if self.group_menu {
            match e {
                WindowEvent::MouseDown(MouseButton::Left) => {
                    let hit = self.hit_at(x, y);
                    self.group_menu = false;
                    if let Some(Hit::MatrixGroup(group)) = hit {
                        self.matrix.jump_group(group);
                    }
                    return true;
                }
                WindowEvent::FocusOut
                | WindowEvent::KeyDown(Code::Escape, _)
                | WindowEvent::MouseDown(_) => {
                    self.group_menu = false;
                    return true;
                }
                WindowEvent::MouseMove(..) | WindowEvent::MouseLeave | WindowEvent::KeyUp(..) => (),
                _ => return true,
            }
        }
        match e {
            WindowEvent::FocusOut => self.tab_down = false,
            WindowEvent::KeyUp(Code::Tab, _) => return std::mem::take(&mut self.tab_down),
            WindowEvent::KeyDown(Code::Tab, _) => {
                if self.tab_down {
                    return true;
                }
                if !cx.modifiers().is_empty() {
                    return false;
                }
                self.tab_down = true;
                if self.expression.is_none()
                    && self.browser.naming.is_none()
                    && !self.browser.searching
                    && self.rename.is_none()
                    && self.drag.is_none()
                {
                    cx.focus();
                    if !self
                        .raw_hit_at(x, y)
                        .is_some_and(|h| self.state(h).blocked())
                    {
                        self.toggle_depth(self.hit_at(x, y));
                    }
                }
                return true;
            }
            _ => (),
        }
        if self.rename.is_none()
            && self.expression.is_none()
            && self.browser.naming.is_none()
            && !self.browser.searching
            && !(self.orbit_menu && point_in_rect(x, y, ORBIT_MENU))
            && self.scroll_event(cx, e, x, y)
        {
            return true;
        }
        let hit = self.hit_at(x, y);
        if self.browser.searching {
            match *e {
                WindowEvent::KeyDown(Code::Enter | Code::NumpadEnter | Code::Escape, _)
                | WindowEvent::FocusOut => {
                    self.browser.searching = false;
                }
                WindowEvent::KeyDown(Code::Backspace, _) => {
                    self.browser.query.pop();
                    self.browser.first = 0;
                    self.browser.refresh();
                }
                WindowEvent::CharInput(ch)
                    if !ch.is_control() && self.browser.query.chars().count() < 36 =>
                {
                    self.browser.query.push(ch);
                    self.browser.first = 0;
                    self.browser.refresh();
                }
                WindowEvent::MouseDown(_) if !point_in_rect(x, y, SEARCH_BOX) => {
                    self.browser.searching = false;
                    return self.handle(cx, e, x, y);
                }
                WindowEvent::KeyDown(..) | WindowEvent::KeyUp(..) | WindowEvent::CharInput(_) => (),
                _ => return self.handle(cx, e, x, y),
            }
            return true;
        }
        if let Some(name) = &mut self.browser.naming {
            match *e {
                WindowEvent::KeyDown(Code::Enter | Code::NumpadEnter, _) => self.finish_save(cx),
                WindowEvent::KeyDown(Code::Escape, _) | WindowEvent::FocusOut => {
                    self.browser.naming = None
                }
                WindowEvent::KeyDown(Code::Backspace, _) => {
                    name.pop();
                }
                WindowEvent::CharInput(ch) if !ch.is_control() && name.chars().count() < 36 => {
                    name.push(ch)
                }
                WindowEvent::MouseDown(_) if hit != Some(Hit::Save) => {
                    self.browser.naming = None;
                    if hit == Some(Hit::Page(Page::Library)) {
                        self.open_page(Page::Library);
                    }
                    return true;
                }
                WindowEvent::KeyDown(..) | WindowEvent::KeyUp(..) | WindowEvent::CharInput(_) => (),
                _ => return self.handle(cx, e, x, y),
            }
            return true;
        }
        if hit.is_none()
            && self.drag.is_none()
            && self.rename.is_none()
            && self.expression.is_none()
            && matches!(
                e,
                WindowEvent::MouseDown(_)
                    | WindowEvent::MouseDoubleClick(_)
                    | WindowEvent::MouseScroll(..)
            )
            && self
                .raw_hit_at(x, y)
                .is_some_and(|h| self.state(h).blocked())
        {
            self.hover = Some((x, y));
            return true;
        }
        self.follow_parameter(e, x, hit);
        if matches!(e, WindowEvent::MouseDown(_) | WindowEvent::MouseScroll(..)) {
            self.slide = None;
            self.animating.set(false);
        }
        let start = matches!(
            e,
            WindowEvent::MouseDown(_)
                | WindowEvent::MouseDoubleClick(_)
                | WindowEvent::MouseScroll(..)
        ) || (self.rename.is_some() || self.expression.is_some())
            && matches!(e, WindowEvent::KeyDown(Code::Enter | Code::NumpadEnter, _));
        if start && self.drag.is_none() {
            let skip = matches!(
                hit,
                Some(
                    Hit::History(_)
                        | Hit::Piano
                        | Hit::Page(_)
                        | Hit::Eco
                        | Hit::Rail(_)
                        | Hit::EditSource(_)
                        | Hit::Oscillator(_)
                        | Hit::EqToggle
                        | Hit::RackSlot(_)
                        | Hit::Reveal(_)
                        | Hit::InspectBack
                        | Hit::Pin
                        | Hit::InspectAxis(_)
                        | Hit::InspectScene(_)
                        | Hit::Theme
                        | Hit::GroupMenu
                        | Hit::MorphJump
                        | Hit::FinishRouting
                        | Hit::Refresh
                        | Hit::Save
                        | Hit::SaveDirect
                        | Hit::FilterTag(_)
                        | Hit::FilterFav
                        | Hit::FilterAll
                        | Hit::FilterMode
                        | Hit::PresetTag(_)
                        | Hit::LoadPart(_)
                        | Hit::LoadAll
                        | Hit::Search
                        | Hit::ClearSearch
                        | Hit::Fav(_)
                )
            ) && self.rename.is_none()
                && self.expression.is_none();
            self.history.staged = (!skip).then(|| Box::new(Program::capture(&self.controls)));
        }
        self.dirty.set(false);
        let handled = self.handle(cx, e, x, y);
        if self.dirty.get() {
            self.history.commit();
        }
        if self.drag.is_none() {
            self.history.staged = None;
        }
        handled
    }
}

impl Surface {
    fn load_component(&mut self, cx: &mut EventContext, source: Program) {
        let mask = self.browser.load_parts;
        if mask == 0 {
            self.browser.status = Some("Enable a load part");
            return;
        }
        self.controls.set_solo(None);
        if mask == LOAD_ALL {
            self.restore_program(cx, source);
            return;
        }
        let mut p = Program::capture(&self.controls);
        let has = |bit: usize| (mask & (1 << bit)) != 0;
        for (i, channel) in CHANNEL.into_iter().enumerate() {
            let take = (has(0)
                && (channel < 147
                    || i >= ORIGINAL_N
                    || (DRIFT..PLAYBACK).contains(&i)
                    || (NETWORK..=MATRIX_MIX).contains(&i)))
                || (has(1) && (147..234).contains(&channel))
                || (has(2) && matches!(i, 13..=20 | 32..=41 | 182..=195))
                || (has(3) && (FX..GLIDE).contains(&i))
                || (has(4) && (ORBIT..GRAIN).contains(&i))
                || (has(5)
                    && ((SHAPE..NETWORK).contains(&i)
                        || (CURVE_Y..CORE_PAD).contains(&i)
                        || (BODY..DRIFT).contains(&i)
                        || matches!(i, 21..=30 | 47..=48 | 79..=80 | 181 | DRIVE3..=CURVE3_Y)));
            if take {
                p.live.knobs[i] = source.live.knobs[i];
                for s in 0..SOURCES.len() {
                    p.live.depth[s][i] = source.live.depth[s][i];
                }
            }
        }
        if has(0) {
            p.design.offsets = source.design.offsets;
            p.library.tables = source.library.tables;
            p.library.clips = source.library.clips;
            p.library.engines = source.library.engines;
            p.library.rates = source.library.rates;
        }
        if has(1) {
            p.design.filter_fm = source.design.filter_fm;
        }
        if has(2) {
            p.design.lfos = source.design.lfos;
            p.design.curves = source.design.curves;
            p.design.generators = source.design.generators;
            p.macros = source.macros;
        }
        if has(3) {
            p.design.order = source.design.order;
        }
        if has(4) {
            p.bank = source.bank;
            p.library.capture = source.library.capture;
            p.library.snapshots = source.library.snapshots;
            p.routes = source.routes;
            p.design.pad = source.design.pad;
            p.design.scene_via = source.design.scene_via;
            p.cue = source.cue;
            p.morph = source.morph;
            p.fade = source.fade;
        } else {
            p.cue = LIVE;
            p.morph = [0.; 6];
        }
        self.restore_program(cx, p);
        self.browser.status = Some("Loaded");
    }
    fn library_option(&mut self, cx: &mut EventContext, i: LibraryControl) {
        use std::sync::atomic::Ordering;
        let b = &mut self.browser;
        match i {
            LibraryControl::Learn => {
                let on = self.monitor.learn.load(Ordering::Relaxed) == 0;
                self.monitor
                    .learn
                    .store(if on { b.target + 1 } else { 0 }, Ordering::Relaxed);
            }
            LibraryControl::Clear => {
                self.monitor.learn.store(0, Ordering::Relaxed);
                self.controls.design.write().midi[b.target] = 0;
                self.bank_edited(cx);
            }
            _ => (),
        }
    }
}
