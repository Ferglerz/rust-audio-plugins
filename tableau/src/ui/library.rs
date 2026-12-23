use super::*;
use crate::{
    performance::{Mode, Scale},
    program::{self, Program},
};
use nih_plug::prelude::FloatParam;
use pleasant_ui::param;
use std::{fs, path::PathBuf};

#[derive(Default)]
pub(super) struct Browser {
    pub component: usize,
    pub filter: usize,
    pub target: usize,
    pub catalog: std::collections::BTreeMap<PathBuf, (usize, bool)>,
    pub paths: Vec<PathBuf>,
    pub factory: usize,
    pub first: usize,
    pub naming: Option<String>,
    pub status: Option<&'static str>,
}
impl Browser {
    pub fn refresh(&mut self) {
        match program::directory()
            .ok_or("No home folder")
            .and_then(|p| program::list(&p))
        {
            Ok(mut paths) => {
                self.catalog = program::directory()
                    .and_then(|p| fs::read(p.join(".tableau-index.json")).ok())
                    .and_then(|b| serde_json::from_slice(&b).ok())
                    .unwrap_or_default();
                paths.retain(|p| {
                    let (tag, fav) = self.tags(p);
                    self.filter == 0
                        || if self.filter == 1 {
                            fav
                        } else {
                            self.filter == tag
                        }
                });
                self.paths = paths;
                self.first = self.first.min(self.paths.len().saturating_sub(PRESET_ROWS));
                self.status = None;
            }
            Err(message) => self.status = Some(message),
        }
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
        *design = p.design;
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
            Hit::Tag(i, true) => self.browser.mark(i, None),
            Hit::LibraryOption(i) => self.library_option(cx, i),
            Hit::Factory(i) => self.load_component(cx, Program::factory(self.browser.factory + i)),
            Hit::User(i) => {
                if let Some(path) = self.browser.paths.get(self.browser.first + i) {
                    match Program::load(path) {
                        Ok(p) => self.load_component(cx, p),
                        Err(error) => self.browser.status = Some(error),
                    }
                }
            }
            Hit::Refresh => self.browser.refresh(),
            Hit::Save => {
                if self.browser.naming.is_some() {
                    self.finish_save(cx);
                } else {
                    self.browser.status = None;
                    self.browser.naming = Some(String::new());
                }
            }
            _ => (),
        }
    }
    fn finish_save(&mut self, cx: &mut EventContext) {
        let Some(name) = &self.browser.naming else {
            return;
        };
        let program = Program::capture(&self.controls);
        match program::directory()
            .ok_or("No home folder")
            .and_then(|p| program.save(&p, name))
        {
            Ok(path) => {
                self.controls.setup.write().name = name.trim().into();
                self.browser.naming = None;
                self.browser.refresh();
                self.browser.first = self
                    .browser
                    .paths
                    .iter()
                    .position(|p| p == &path)
                    .unwrap_or(0)
                    .min(self.browser.paths.len().saturating_sub(PRESET_ROWS));
                self.browser.status = Some("Saved");
                self.bank_edited(cx);
            }
            Err(e) => self.browser.status = Some(e),
        }
    }
    pub(super) fn play_action(&mut self, cx: &mut EventContext, h: Hit) {
        self.assets.error = None;
        match h {
            Hit::Scale(true) => {
                let result = sources::choose_file(true).and_then(|file| {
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
            && !(self.orbit_menu && point_in_rect(x, y, ORBIT_MENU))
            && self.scroll_event(cx, e, x, y)
        {
            return true;
        }
        let hit = self.hit_at(x, y);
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

impl Browser {
    pub fn tags(&self, path: &std::path::Path) -> (usize, bool) {
        self.catalog.get(path).copied().unwrap_or_default()
    }
    pub(super) fn mark(&mut self, i: usize, category: Option<usize>) {
        let Some(path) = self.paths.get(self.first + i) else {
            return;
        };
        let Some(dir) = program::directory() else {
            return;
        };
        let entry = self.catalog.entry(path.clone()).or_default();
        if let Some(tag) = category {
            entry.0 = tag;
        } else {
            entry.1 = !entry.1;
        }
        let save = || -> std::io::Result<()> {
            let tmp = dir.join(".tableau-index.tmp");
            fs::write(&tmp, serde_json::to_vec(&self.catalog)?)?;
            fs::rename(tmp, dir.join(".tableau-index.json"))
        };
        if save().is_err() {
            self.status = Some("Index unavailable");
        } else {
            self.refresh();
        }
    }
}
impl Surface {
    fn load_component(&mut self, cx: &mut EventContext, source: Program) {
        self.controls.set_solo(None);
        if self.browser.component == 0 {
            self.restore_program(cx, source);
            return;
        }
        let mut p = Program::capture(&self.controls);
        let part = self.browser.component;
        for (i, channel) in CHANNEL.into_iter().enumerate() {
            let take = match part {
                1 => {
                    channel < 147
                        || i >= ORIGINAL_N
                        || (DRIFT..PLAYBACK).contains(&i)
                        || (NETWORK..=MATRIX_MIX).contains(&i)
                }
                2 => (147..234).contains(&channel),
                3 => matches!(i,13..=20|32..=41|182..=195),
                4 => (FX..GLIDE).contains(&i),
                6 => {
                    (SHAPE..NETWORK).contains(&i)
                        || (CURVE_Y..CORE_PAD).contains(&i)
                        || matches!(i,21..=30|47..=48|79..=80|DRIVE3..=CURVE3_Y)
                }
                _ => false,
            };
            if take {
                p.live.knobs[i] = source.live.knobs[i];
                for s in 0..SOURCES.len() {
                    p.live.depth[s][i] = source.live.depth[s][i];
                }
            }
        }
        match part {
            1 => {
                p.design.offsets = source.design.offsets;
                p.library.tables = source.library.tables;
                p.library.clips = source.library.clips;
                p.library.engines = source.library.engines;
            }
            2 => p.design.filter_fm = source.design.filter_fm,
            3 => {
                p.design.lfos = source.design.lfos;
                p.design.curves = source.design.curves;
                p.design.generators = source.design.generators;
                p.macros = source.macros;
            }
            4 => {
                p.design.order = source.design.order;
            }
            5 => {
                p.bank = source.bank;
                p.library.capture = source.library.capture;
                p.library.snapshots = source.library.snapshots;
                p.routes = source.routes;
                p.design.pad = source.design.pad;
                p.design.scene_via = source.design.scene_via;
            }
            _ => (),
        }
        p.cue = LIVE;
        p.morph = [0.; 6];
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
