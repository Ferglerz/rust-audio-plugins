use super::*;
mod banks;
pub(super) use banks::PresetBank;
use crate::{
    performance::Scale,
    program::{self, Edit, Program},
};
use nih_plug::prelude::FloatParam;
use nih_plug_vizia::widgets::util::ModifiersExt;
use pleasant_ui::param;
use std::{
    collections::{BTreeMap, BTreeSet, HashSet},
    fs,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Serialize, Deserialize)]
pub(super) struct PresetMeta {
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub fav: bool,
    #[serde(default)]
    pub brightness: Option<f32>,
    #[serde(default)]
    pub brightness_mtime: Option<u64>,
    #[serde(default)]
    pub last_used: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acoustic_scenes: Option<[Option<crate::biosphere::AcousticMetrics>; SLOTS.len()]>,
}

/// Vizia UI notification emitted by the frame timer when a background 24 kHz
/// scene measurement completes so the preset browser and Orbit planets refresh.
pub(super) struct MeasurementReady;

pub(super) struct MeasuredPreset {
    pub key: String,
    pub mtime: Option<u64>,
    pub measured: crate::biosphere::MeasuredProgram,
}

struct MeasureJob {
    key: String,
    mtime: Option<u64>,
    program: Program,
}

/// Single low-priority background thread that renders saved presets at 24 kHz
/// (1.0 s per occupied scene) without touching live playback or stalling the UI.
pub(super) struct SceneMeasurer {
    submit: Option<mpsc::Sender<MeasureJob>>,
    done: mpsc::Receiver<MeasuredPreset>,
    ready: Arc<AtomicBool>,
    handle: Option<thread::JoinHandle<()>>,
}

impl Default for SceneMeasurer {
    fn default() -> Self {
        let (_, done) = mpsc::channel();
        Self {
            submit: None,
            done,
            ready: Arc::new(AtomicBool::new(false)),
            handle: None,
        }
    }
}

impl Drop for SceneMeasurer {
    fn drop(&mut self) {
        self.submit = None;
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

impl SceneMeasurer {
    pub(super) fn ready_flag(&self) -> Arc<AtomicBool> {
        self.ready.clone()
    }

    fn ensure_started(&mut self) {
        if self.submit.is_some() {
            return;
        }
        let (tx, rx) = mpsc::channel::<MeasureJob>();
        let (res_tx, res_rx) = mpsc::channel::<MeasuredPreset>();
        let ready = self.ready.clone();
        if let Ok(handle) = thread::Builder::new()
            .name("Tableau 24kHz measure".into())
            .spawn(move || {
                while let Ok(job) = rx.recv() {
                    let measured = crate::biosphere::measure_program_24khz(&job.program);
                    if res_tx
                        .send(MeasuredPreset {
                            key: job.key,
                            mtime: job.mtime,
                            measured,
                        })
                        .is_err()
                    {
                        break;
                    }
                    ready.store(true, Ordering::Release);
                    thread::yield_now();
                }
            })
        {
            self.submit = Some(tx);
            self.done = res_rx;
            self.handle = Some(handle);
        }
    }

    pub(super) fn enqueue(&mut self, key: String, mtime: Option<u64>, program: Program) {
        self.ensure_started();
        if let Some(tx) = &self.submit {
            let _ = tx.send(MeasureJob {
                key,
                mtime,
                program,
            });
        }
    }

    pub(super) fn try_recv(&self) -> Option<MeasuredPreset> {
        self.done.try_recv().ok()
    }
}

#[derive(Clone)]
pub(super) enum PresetSource {
    File(PathBuf),
    Shipped(usize),
}

#[derive(Clone)]
pub(super) struct PresetEntry {
    pub bank: PresetBank,
    pub key: String,
    shadowed: bool,
    pub name: String,
    pub source: PresetSource,
    pub tags: u16,
    pub fav: bool,
    pub brightness: f32,
    pub last_used: Option<u64>,
}

pub(super) struct TagEditor {
    pub name: String,
    pub tags: u16,
}

// Keep the development review list independent of the scanned library. A
// broken or temporarily missing file must still be listed for investigation.
type DamagedPresets = BTreeMap<String, BTreeSet<String>>;
const DAMAGED_FILE: &str = "Damaged presets.json";

fn read_damaged(dir: &Path) -> std::io::Result<DamagedPresets> {
    match fs::read(dir.join(DAMAGED_FILE)) {
        Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Default::default()),
        Err(e) => Err(e),
    }
}

pub(super) struct Browser {
    pub bank: PresetBank,
    pub banks: Vec<PresetBank>,
    pub creating_bank: bool,
    loaded_bank: Option<PresetBank>,
    pub root: Option<PathBuf>,
    all: Vec<PresetEntry>,
    pub catalog_revision: u64,
    pub load_parts: u8,
    pub selected: Option<String>,
    pub filter_tags: u16,
    pub fav_only: bool,
    pub match_all: bool,
    pub sort_by_brightness: bool,
    pub query: String,
    pub searching: bool,
    pub target: usize,
    pub catalog: BTreeMap<String, PresetMeta>,
    damaged: DamagedPresets,
    pub entries: Vec<PresetEntry>,
    pub total: usize,
    pub first: usize,
    pub tag_target: Option<String>,
    pub tag_editor: Option<TagEditor>,
    pub naming: Option<String>,
    pub status: Option<&'static str>,
}

impl Default for Browser {
    fn default() -> Self {
        Self {
            bank: PresetBank::All,
            banks: vec![PresetBank::All, PresetBank::Recents, PresetBank::Favourites],
            creating_bank: false,
            loaded_bank: None,
            root: program::directory(),
            all: Vec::new(),
            catalog_revision: 0,
            load_parts: LOAD_ALL,
            selected: None,
            filter_tags: 0,
            fav_only: false,
            match_all: false,
            sort_by_brightness: false,
            query: String::new(),
            searching: false,
            target: 0,
            catalog: BTreeMap::new(),
            damaged: Default::default(),
            entries: Vec::new(),
            total: 0,
            first: 0,
            tag_target: None,
            tag_editor: None,
            naming: None,
            status: None,
        }
    }
}

fn unix_secs_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

fn file_mtime_secs(path: &Path) -> Option<u64> {
    fs::metadata(path)
        .ok()?
        .modified()
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .map(|d| d.as_secs())
}

impl Browser {
    // A partial load moves the browser selection but leaves the patch in its
    // original bank. On opening a project we only have the saved sound name.
    pub(super) fn patch_bank(&self, name: &str) -> Option<&PresetBank> {
        self.loaded_bank.as_ref().or_else(|| {
            let mut matches = self.all.iter().filter(|e| !e.shadowed && e.name == name);
            let first = matches.next()?;
            matches.next().is_none().then_some(&first.bank)
        })
    }

    pub(super) fn all_entries(&self) -> &[PresetEntry] {
        &self.all
    }

    pub fn meta_for(&self, name: &str) -> (u16, bool) {
        if let Some(meta) = self.catalog.get(name) {
            let refs: Vec<&str> = meta.tags.iter().map(String::as_str).collect();
            (program::tag_mask(&refs), meta.fav)
        } else {
            (program::shipped_tags(name), false)
        }
    }

    pub fn refresh(&mut self) {
        let dir = self.root.clone();
        self.refresh_in(dir.as_deref());
    }

    pub(super) fn refresh_in(&mut self, dir: Option<&Path>) {
        if preset_review_enabled() {
            match dir.map(read_damaged).transpose() {
                Ok(list) => self.damaged = list.unwrap_or_default(),
                Err(_) => self.status = Some("Cannot read damaged preset list"),
            }
        }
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
                        migrated.insert(
                            stem,
                            PresetMeta {
                                tags,
                                fav,
                                ..Default::default()
                            },
                        );
                    }
                    self.catalog = migrated;
                }
            }
        }
        let mut all = self.discover(dir);
        all.sort_by_cached_key(|e| e.name.to_lowercase());
        self.all = all;
        self.catalog_revision = self.catalog_revision.wrapping_add(1);
        self.filter();
    }

    pub(super) fn cached_file_brightness(&mut self, key: &str, path: &Path) -> (f32, bool) {
        let mtime = file_mtime_secs(path);
        if let Some(meta) = self.catalog.get(key) {
            if let Some(b) = meta.brightness {
                if mtime.is_none() || meta.brightness_mtime == mtime {
                    return (b.clamp(0., 1.), false);
                }
            }
        }
        let brightness = Program::load(path)
            .map(|p| program::estimate_brightness(&p))
            .unwrap_or(0.5);
        let (tags, fav) = self.meta_for(key);
        let entry = self
            .catalog
            .entry(key.to_owned())
            .or_insert_with(|| PresetMeta {
                tags: program::tags_from_mask(tags),
                fav,
                ..Default::default()
            });
        entry.brightness = Some(brightness);
        entry.brightness_mtime = mtime;
        (brightness, true)
    }

    pub(super) fn acoustic_for(
        &self,
        key: &str,
    ) -> Option<&[Option<crate::biosphere::AcousticMetrics>; SLOTS.len()]> {
        self.catalog.get(key)?.acoustic_scenes.as_ref()
    }

    pub(super) fn apply_measurement(&mut self, m: MeasuredPreset) {
        let brightness = m.measured.brightness.clamp(0., 1.);
        let (tags, fav) = self.meta_for(&m.key);
        let entry = self
            .catalog
            .entry(m.key.clone())
            .or_insert_with(|| PresetMeta {
                tags: program::tags_from_mask(tags),
                fav,
                ..Default::default()
            });
        entry.brightness = Some(brightness);
        if m.mtime.is_some() {
            entry.brightness_mtime = m.mtime;
        }
        entry.acoustic_scenes = Some(m.measured.scenes);
        for item in &mut self.all {
            if item.key == m.key {
                item.brightness = brightness;
            }
        }
        for item in &mut self.entries {
            if item.key == m.key {
                item.brightness = brightness;
            }
        }
        self.catalog_revision = self.catalog_revision.wrapping_add(1);
        if let Some(dir) = self.root.clone() {
            let _ = self.persist_index(&dir);
        }
        if self.sort_by_brightness {
            self.filter();
        }
    }

    pub(super) fn record_recent(&mut self, key: &str, brightness: Option<f32>) {
        let now = unix_secs_now().max(1);
        let max_prev = self
            .catalog
            .values()
            .filter_map(|m| m.last_used)
            .max()
            .unwrap_or(0);
        let stamp = now.max(max_prev.saturating_add(1));
        let (tags, fav) = self.meta_for(key);
        let entry = self
            .catalog
            .entry(key.to_owned())
            .or_insert_with(|| PresetMeta {
                tags: program::tags_from_mask(tags),
                fav,
                ..Default::default()
            });
        entry.last_used = Some(stamp);
        if let Some(b) = brightness {
            entry.brightness = Some(b.clamp(0., 1.));
        }
        self.catalog_revision = self.catalog_revision.wrapping_add(1);
        for item in &mut self.all {
            if item.key == key {
                item.last_used = Some(stamp);
                if let Some(b) = brightness {
                    item.brightness = b.clamp(0., 1.);
                }
            }
        }
        if let Some(dir) = self.root.clone() {
            let _ = self.persist_index(&dir);
        }
        if self.bank == PresetBank::Recents {
            self.filter();
        }
    }

    // Typing and switching banks never rescan a developer's folders.
    pub(super) fn filter(&mut self) {
        self.total = self.all.iter().filter(|e| !e.shadowed).count();
        let q = self.query.trim().to_lowercase();
        let filter = self.filter_tags;
        let fav_only = self.fav_only;
        let match_all = self.match_all;
        let matches = |e: &&PresetEntry| {
            match &self.bank {
                PresetBank::All => {
                    if e.shadowed {
                        return false;
                    }
                }
                PresetBank::Recents => {
                    if e.shadowed || e.last_used.is_none() {
                        return false;
                    }
                }
                PresetBank::Favourites => {
                    if e.shadowed || !e.fav {
                        return false;
                    }
                }
                bank => {
                    if &e.bank != bank {
                        return false;
                    }
                }
            }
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
                if !name_hit && !tag_hit && !e.bank.label().to_lowercase().contains(&q) {
                    return false;
                }
            }
            true
        };
        let mut entries: Vec<PresetEntry> = self.all.iter().filter(matches).cloned().collect();
        if self.sort_by_brightness {
            entries.sort_by(|a, b| {
                a.brightness
                    .total_cmp(&b.brightness)
                    .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            });
        } else if self.bank == PresetBank::Recents {
            entries.sort_by(|a, b| {
                b.last_used
                    .unwrap_or(0)
                    .cmp(&a.last_used.unwrap_or(0))
                    .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            });
            entries.truncate(48);
        }
        self.entries = entries;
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

    pub(super) fn is_damaged(&self, entry: &PresetEntry) -> bool {
        !self.damaged.is_empty()
            && self
                .damaged
                .get(&entry.bank.menu_label())
                .is_some_and(|names| names.contains(&entry.name))
    }

    fn toggle_damaged(&mut self, row: usize) {
        let Some(entry) = self.entries.get(self.first + row) else {
            return;
        };
        let Some(dir) = self.root.as_deref() else {
            self.status = Some("Preset folder unavailable");
            return;
        };
        // Re-read before editing so two open editors keep each other's marks.
        let Ok(mut list) = read_damaged(dir) else {
            self.status = Some("Cannot read damaged preset list");
            return;
        };
        let bank = entry.bank.menu_label();
        let names = list.entry(bank.clone()).or_default();
        if self.is_damaged(entry) {
            names.remove(&entry.name);
            if names.is_empty() {
                list.remove(&bank);
            }
        } else {
            names.insert(entry.name.clone());
        }
        let save = || -> std::io::Result<()> {
            fs::create_dir_all(dir)?;
            let tmp = dir.join(".tableau-damaged.tmp");
            fs::write(&tmp, serde_json::to_vec_pretty(&list)?)?;
            fs::rename(tmp, dir.join(DAMAGED_FILE))
        };
        if save().is_ok() {
            self.damaged = list;
            self.status = None;
        } else {
            self.status = Some("Cannot save damaged preset list");
        }
    }

    pub(super) fn toggle_fav_in(&mut self, dir: Option<&Path>, index: usize) {
        let Some(name) = self.entries.get(self.first + index).map(|e| e.key.clone()) else {
            return;
        };
        let (tags, fav) = self.meta_for(&name);
        let entry = self.catalog.entry(name).or_insert_with(|| PresetMeta {
            tags: program::tags_from_mask(tags),
            fav,
            ..Default::default()
        });
        entry.fav = !entry.fav;
        if let Some(d) = dir {
            if !self.persist_index(d) {
                return;
            }
        }
        self.refresh_in(dir);
    }

    pub(super) fn set_tags_in(&mut self, dir: Option<&Path>, name: &str, tags: u16) -> bool {
        let (old_tags, fav) = self.meta_for(name);
        if old_tags == tags {
            return true;
        }
        let prev = self.catalog.get(name).cloned().unwrap_or_default();
        let before = self.catalog.insert(
            name.to_owned(),
            PresetMeta {
                tags: program::tags_from_mask(tags),
                fav,
                ..prev
            },
        );
        if dir.is_some_and(|d| !self.persist_index(d)) {
            if let Some(before) = before {
                self.catalog.insert(name.to_owned(), before);
            } else {
                self.catalog.remove(name);
            }
            return false;
        }
        self.refresh_in(dir);
        true
    }
}

impl Surface {
    fn restore_program(
        &mut self,
        cx: &mut EventContext,
        mut p: Program,
        preset_load: bool,
        swap_scenes: bool,
    ) {
        let outgoing_scenes = swap_scenes.then(|| self.capture_scene_rows());
        let incoming_occupied = std::array::from_fn(|i| p.bank.slots[i].is_some());
        let c = self.controls.clone();
        let locks = *c.orbit_locks.read();
        let mut revision = c.patch_load.write();
        if preset_load {
            self.orbit_menu = false;
            self.orbit_panels.biospheres = false;
            c.set_solo(None);
            if locks.orbit_playback {
                let current_pad = c.design.read().pad;
                p.design.pad = current_pad;
                for key in ORBIT_CONTROLS {
                    let dest = &c.live[CHANNEL[key]];
                    p.live.knobs[key] = dest.knob.unmodulated_plain_value();
                    for (s, route) in dest.routes.iter().enumerate() {
                        p.live.depth[s][key] = route.amount.unmodulated_plain_value();
                    }
                }
            }
            if !locks.mouse_latch && crate::studio::pick(p.live.knobs[199], 6) != 0 {
                *c.orbit_latch.write() = false;
                self.orbit_tracking = false;
            }
        }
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
        self.disarm();
        self.selected = None;
        self.confirm_clear = false;
        self.rename = None;
        self.assets.error = None;
        self.browser.status = None;
        self.browser.selected = None;
        self.bank_edited(cx);
        if let Some(before) = outgoing_scenes {
            self.start_scene_swap(before, incoming_occupied);
        }
        if preset_load {
            let next = c.next_patch_revision(revision.unwrap_or(c.patch_revision.value()));
            *revision = Some(next);
            param::set_normalized_once(cx, c.patch_revision.as_ptr(), c.patch_revision.preview_normalized(next));
        }
    }
    pub(super) fn history_step(&mut self, cx: &mut EventContext, redo: bool) {
        match self.history.step(redo, &self.controls) {
            Some(Edit::Sound(p)) => {
                let patch_changed = p.setup.name != self.controls.setup.read().name;
                if patch_changed {
                    self.browser.loaded_bank = None;
                }
                self.restore_program(cx, *p, patch_changed, patch_changed);
            }
            Some(Edit::JumpSpeed(n)) => {
                param::set_normalized_once(cx, self.controls.fade.as_ptr(), n);
            }
            Some(Edit::Voicing(mode)) => {
                *self.controls.mode_override.write() = mode;
                self.bank_edited(cx);
            }
            None => (),
        }
    }
    pub(super) fn library_action(&mut self, cx: &mut EventContext, h: Hit) {
        match h {
            Hit::Damaged(i) if preset_review_enabled() => self.browser.toggle_damaged(i),
            Hit::Fav(i) => {
                let dir = self.browser.root.clone();
                self.browser.toggle_fav_in(dir.as_deref(), i);
            }
            Hit::FilterTag(bit) => {
                self.browser.filter_tags ^= 1 << bit;
                self.browser.first = 0;
                self.browser.filter();
            }
            Hit::FilterFav => {
                self.browser.fav_only = !self.browser.fav_only;
                self.browser.first = 0;
                self.browser.filter();
            }
            Hit::FilterAll => {
                self.browser.bank = PresetBank::All;
                self.browser.filter_tags = 0;
                self.browser.fav_only = false;
                self.browser.first = 0;
                self.browser.filter();
            }
            Hit::FilterMode => {
                self.browser.match_all = !self.browser.match_all;
                self.browser.first = 0;
                self.browser.filter();
            }
            Hit::EditPresetTags => {
                let target = self
                    .browser
                    .tag_target
                    .as_ref()
                    .or(self.browser.selected.as_ref())
                    .cloned()
                    .unwrap_or_else(|| self.controls.setup.read().name.clone());
                let (tags, _) = self.browser.meta_for(&target);
                self.browser.status = None;
                self.browser.tag_editor = Some(TagEditor { name: target, tags });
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
                self.browser.filter();
            }
            Hit::LibraryOption(i) => self.library_option(cx, i),
            Hit::Preset(i) => self.load_entry(cx, self.browser.first + i),
            Hit::Refresh => {
                self.browser.status = None;
                self.browser.refresh();
            }
            Hit::SaveDirect => {
                let name = self.controls.setup.read().name.clone();
                self.save_named(cx, &name);
            }
            Hit::Save | Hit::NewBank => {
                if self.browser.naming.is_some() {
                    self.finish_save(cx);
                } else {
                    self.browser.searching = false;
                    self.browser.status = None;
                    self.browser.creating_bank = h == Hit::NewBank;
                    self.browser.naming = Some(String::new());
                }
            }
            Hit::ImportPreset => self.import_preset(cx),
            _ => (),
        }
    }
    fn save_named(&mut self, cx: &mut EventContext, name: &str) {
        let trimmed = name.trim();
        let direct = self.browser.naming.is_none();
        let destination = if direct {
            self.browser.loaded_bank.as_ref().unwrap_or(&PresetBank::User)
        } else {
            &self.browser.bank
        };
        let bank = match destination {
            PresetBank::Folder(_) => destination.clone(),
            _ => PresetBank::User,
        };
        let mut program = Program::capture(&self.controls);
        // An explicit Save authors the audible mode. Browsing, undo and
        // partial loads never bake an override into a patch.
        program.setup.mode = self.controls.playing_mode();
        match self.browser.root.as_deref()
            .ok_or("No home folder")
            .and_then(|root| bank.destination(root))
            .and_then(|dir| program.save(&dir, trimmed))
        {
            Ok(saved_path) => {
                {
                    let mut setup = self.controls.setup.write();
                    setup.name = trimmed.into();
                    setup.mode = program.setup.mode;
                }
                self.browser.naming = None;
                self.browser.loaded_bank = Some(bank.clone());
                let saved_key = bank.key(trimmed);
                let brightness = program::estimate_brightness(&program);
                let mtime = file_mtime_secs(&saved_path);
                self.browser.record_recent(&saved_key, Some(brightness));
                self.browser.reveal_file(bank, trimmed);
                self.browser.status = Some("Saved");
                // Instant save UX: perform 24 kHz audio-aware scene measurement
                // asynchronously on a dedicated low-priority background thread.
                self.measurer.enqueue(saved_key, mtime, program);
                self.bank_edited(cx);
            }
            Err(e) => self.browser.status = Some(e),
        }
    }
    fn finish_save(&mut self, cx: &mut EventContext) {
        let Some(name) = self.browser.naming.clone() else {
            return;
        };
        if self.browser.creating_bank {
            match self.browser.root.as_deref()
                .ok_or("No home folder")
                .and_then(|root| PresetBank::create(root, &name))
            {
                Ok(bank) => {
                    self.browser.naming = None;
                    self.browser.creating_bank = false;
                    self.browser.bank = bank;
                    self.browser.tag_target = None;
                    self.browser.status = Some("Galaxy created");
                    self.browser.first = 0;
                    self.browser.refresh();
                }
                Err(e) => self.browser.status = Some(e),
            }
        } else {
            self.save_named(cx, &name);
        }
    }
    fn import_preset(&mut self, cx: &mut EventContext) {
        let bank = match &self.browser.bank {
            PresetBank::Folder(_) => self.browser.bank.clone(),
            _ => PresetBank::User,
        };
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
            let dir = self.browser.root.as_deref().ok_or("No home folder")?;
            program.save(&bank.destination(dir)?, &name)?;
            Ok(Some((name, program)))
        });
        match result {
            Ok(Some((name, program))) => {
                self.load_component(cx, program);
                if self.browser.load_parts == LOAD_ALL {
                    self.browser.loaded_bank = Some(bank.clone());
                }
                self.browser.reveal_file(bank, &name);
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
            Hit::Voicing(mode) => {
                let mut current = self.controls.mode_override.write();
                if *current == mode {
                    return;
                }
                self.history.record(Edit::Voicing(*current));
                *current = mode;
            }
            Hit::KeepPatchTails => {
                let mut enabled = self.controls.keep_patch_tails.write();
                *enabled = !*enabled;
            }
            _ => return,
        }
        self.bank_edited(cx);
    }

    // Host parameter changes arrive after the Vizia event. Keep a single
    // before-image per gesture and commit only when an edit actually occurs.
    pub(super) fn input(&mut self, cx: &mut EventContext, e: &WindowEvent, x: f32, y: f32) -> bool {
        self.poll_measurements();
        self.track_orbit(cx, e, x, y);
        let was_editing =
            self.rename.is_some() || self.expression.is_some() || self.browser.naming.is_some();
        let handled = self.input_inner(cx, e, x, y);
        let is_editing =
            self.rename.is_some() || self.expression.is_some() || self.browser.naming.is_some();
        pleasant_ui::value_edit::sync_text_input(cx, was_editing, is_editing);
        handled
    }

    fn input_inner(&mut self, cx: &mut EventContext, e: &WindowEvent, x: f32, y: f32) -> bool {
        if self.capture.is_some() {
            self.capture_input(cx, e, x, y);
            return true;
        }
        if self.browser.tag_editor.is_some() {
            self.tag_editor_input(e, x, y);
            return true;
        }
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
        // Promote an armed source drag to an active routing cable only after genuine
        // pointer movement so single-clicking a modulator never flashes a routing preview.
        if let Some(events::Drag::RouteArm { source, start }) = self.drag {
            if matches!(
                e,
                WindowEvent::MouseMove(..) | WindowEvent::MouseUp(MouseButton::Left)
            ) && (x - start.0).hypot(y - start.1) >= 5.
            {
                self.drag = Some(events::Drag::Route(source));
            }
        }
        // A cable can cross the shared rail's tabs to reach Inspector
        // destinations and Via without releasing the source.
        if matches!(self.drag, Some(events::Drag::Route(_)))
            && matches!(e, WindowEvent::MouseMove(..))
        {
            if self.page != Page::Library && point_in_rect(x, y, SETTINGS_COG) {
                self.open_page(Page::Library);
            } else if let Some(Hit::Rail(open)) = self.hit_at(x, y) {
                self.inspector.show(open);
            }
        }
        if self.compact_orbit() && !self.orbit_panels.clear
            && matches!(self.drag, Some(events::Drag::Route(_)))
            && point_in_rect(x, y, panel_button(2))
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
        if matches!(
            e,
            WindowEvent::MouseDown(..)
                | WindowEvent::MouseUp(..)
                | WindowEvent::MouseScroll(..)
                | WindowEvent::CharInput(_)
        ) || matches!(e, WindowEvent::KeyDown(code, _) if !matches!(code, Code::AltLeft | Code::AltRight))
        {
            self.alt_tap = false;
        }
        match e {
            WindowEvent::FocusOut => {
                self.tab_down = false;
                self.alt_down = false;
                self.alt_tap = false;
            }
            WindowEvent::KeyDown(Code::AltLeft | Code::AltRight, _) => {
                let other_mods = cx.modifiers().command()
                    || cx.modifiers().contains(Modifiers::CTRL)
                    || cx.modifiers().shift();
                if !self.alt_down
                    && !other_mods
                    && self.expression.is_none()
                    && self.browser.naming.is_none()
                    && !self.browser.searching
                    && self.rename.is_none()
                    && self.drag.is_none()
                {
                    self.alt_down = true;
                    self.alt_tap = true;
                }
                return false;
            }
            WindowEvent::KeyUp(Code::AltLeft | Code::AltRight, _) => {
                self.alt_down = false;
                if std::mem::take(&mut self.alt_tap) {
                    if self.inspector.open {
                        self.inspector.show(false);
                    } else {
                        let hovered = self.hover.and_then(|(hx, hy)| self.raw_hit_at(hx, hy));
                        if self.orbit_expanded
                            || !hovered.is_some_and(|hit| self.inspect_parameter(hit))
                        {
                            if self.page == Page::Library {
                                self.open_page(Page::Library);
                            }
                            self.inspector.show(true);
                        }
                    }
                    return true;
                }
                return false;
            }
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
            && (!self.orbit_expanded || self.orbit_panels.presets)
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
                    self.browser.filter();
                }
                WindowEvent::KeyDown(key @ (Code::ArrowUp | Code::ArrowDown), _)
                    if cx.modifiers().is_empty() =>
                {
                    self.step_preset(cx, key == Code::ArrowDown);
                }
                WindowEvent::CharInput(ch)
                    if !ch.is_control() && self.browser.query.chars().count() < 36 =>
                {
                    self.browser.query.push(ch);
                    self.browser.first = 0;
                    self.browser.filter();
                }
                WindowEvent::MouseDown(_)
                    if !point_in_rect(x, y, SEARCH_BOX)
                        && !point_in_rect(x, y, ORBIT_SEARCH_BOX) =>
                {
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
                    } else if hit == Some(Hit::PresetHeader) {
                        self.handle(cx, e, x, y);
                    }
                    return true;
                }
                WindowEvent::KeyDown(..) | WindowEvent::KeyUp(..) | WindowEvent::CharInput(_) => (),
                _ => return self.handle(cx, e, x, y),
            }
            return true;
        }
        if ((self.page == Page::Library && !self.orbit_expanded)
            || (self.orbit_expanded && self.orbit_panels.presets))
            && self.drag.is_none()
            && cx.modifiers().is_empty()
        {
            if let WindowEvent::KeyDown(key @ (Code::ArrowUp | Code::ArrowDown), _) = *e {
                self.step_preset(cx, key == Code::ArrowDown);
                return true;
            }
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
                        | Hit::Wheel(_)
                        | Hit::Page(_)
                        | Hit::Inputs
                        | Hit::Back
                        | Hit::InputDestinations(_)
                        | Hit::InputLinks(..)
                        | Hit::CaptureLive(_)
                        | Hit::CaptureBody
                        | Hit::ClearBody
                        | Hit::InputAction(InputControl::ScListen | InputControl::FreezeRing(_))
                        | Hit::Eco
                        | Hit::Rail(_)
                        | Hit::EditGroup(_)
                        | Hit::MotionExpand(_)
                        | Hit::FilterExpand(_)
                        | Hit::Oscillator(_)
                        | Hit::OrbitButton(0 | 2 | 4)
                        | Hit::OrbitLock(_)
                        | Hit::OrbitTogglePanel(_)
                        | Hit::OrbitClearSky
                        | Hit::OrbitView(_)
                        | Hit::OrbitPresetSort
                        | Hit::PresetHeader
                        | Hit::AtlasGalaxy(_)
                        | Hit::GalaxySpace
                        | Hit::RackToggle(_)
                        | Hit::PreEqToggle(_)
                        | Hit::FilterLoopToggle
                        | Hit::FlowEqFocus(_)
                        | Hit::VocToggle
                        | Hit::RackSlot(_)
                        | Hit::Reveal(_)
                        | Hit::InspectBack
                        | Hit::Pin
                        | Hit::InspectAxis(_)
                        | Hit::InspectScene(_)
                        | Hit::Theme
                        | Hit::Fullscreen
                        | Hit::GroupMenu
                        | Hit::MorphJump
                        | Hit::FinishRouting
                        | Hit::Refresh
                        | Hit::Save
                        | Hit::NewBank
                        | Hit::PresetBank
                        | Hit::SaveDirect
                        | Hit::FilterTag(_)
                        | Hit::FilterFav
                        | Hit::FilterAll
                        | Hit::FilterMode
                        | Hit::EditPresetTags
                        | Hit::LoadPart(_)
                        | Hit::LoadAll
                        | Hit::Voicing(_)
                        | Hit::KeepPatchTails
                        | Hit::Search
                        | Hit::ClearSearch
                        | Hit::Fav(_)
                        | Hit::Damaged(_)
                )
            ) && self.rename.is_none()
                && self.expression.is_none();
            self.history.staged = (!skip).then(|| {
                if hit == Some(Hit::Value(Value::Fade)) {
                    Edit::JumpSpeed(self.controls.fade.unmodulated_normalized_value())
                } else {
                    Edit::sound(&self.controls)
                }
            });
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
    fn tag_editor_input(&mut self, event: &WindowEvent, x: f32, y: f32) {
        let save = match event {
            WindowEvent::MouseMove(..) => {
                self.hover = Some((x, y));
                return;
            }
            WindowEvent::KeyDown(Code::Enter | Code::NumpadEnter, _) => true,
            WindowEvent::KeyDown(Code::Escape, _) => false,
            WindowEvent::MouseDown(MouseButton::Left) if point_in_rect(x, y, TAG_DONE) => true,
            WindowEvent::MouseDown(MouseButton::Left)
                if point_in_rect(x, y, TAG_CANCEL) || !point_in_rect(x, y, TAG_DIALOG) => false,
            WindowEvent::MouseDown(MouseButton::Left) => {
                if let Some(bit) = (0..program::TAGS.len()).find(|&i| point_in_rect(x, y, tag_checkbox(i))) {
                    self.browser.tag_editor.as_mut().unwrap().tags ^= 1 << bit;
                }
                return;
            }
            _ => return,
        };
        let editor = self.browser.tag_editor.take().unwrap();
        let root = self.browser.root.clone();
        if save && !self.browser.set_tags_in(root.as_deref(), &editor.name, editor.tags) {
            self.browser.tag_editor = Some(editor);
        }
    }

    pub(super) fn load_preset_entry(
        &mut self,
        cx: &mut EventContext,
        entry: library::PresetEntry,
        warp: Option<([f32; 3], Ink)>,
        scroll_index: Option<usize>,
    ) {
        let loaded = match entry.source {
            PresetSource::Shipped(idx) => Ok(Program::shipped(idx)),
            PresetSource::File(path) => Program::load(&path).map(|mut p| {
                // Authors may rename a distributed file. Save back to the
                // browser entry, never a sibling with its old embedded name.
                p.setup.name = entry.name.clone();
                p
            }),
        };
        match loaded {
            Ok(p) => {
                if self.browser.load_parts == LOAD_ALL {
                    self.browser.tag_target = None;
                }
                let brightness = program::estimate_brightness(&p);
                self.load_component(cx, p);
                if self.browser.load_parts != 0 {
                    self.browser.record_recent(&entry.key, Some(brightness));
                    self.browser.selected = Some(entry.key);
                    if self.browser.load_parts == LOAD_ALL {
                        self.browser.loaded_bank = Some(entry.bank);
                    }
                    if let Some(index) = scroll_index {
                        let rows = if self.page == Page::Orbit {
                            orbit_preset_rows(self.orbit_panels.load_parts)
                        } else {
                            PRESET_ROWS
                        };
                        let first = &mut self.browser.first;
                        *first = (*first).clamp((index + 1).saturating_sub(rows), index);
                    }
                }
                if let Some((pos, col)) = warp {
                    self.galaxy.borrow_mut().start_warp(pos, col);
                    self.animating.set(true);
                }
                self.ensure_galaxy_neighbors();
            }
            Err(error) => self.browser.status = Some(error),
        }
    }

    pub(super) fn load_entry(&mut self, cx: &mut EventContext, index: usize) {
        let Some(entry) = self.browser.entries.get(index).cloned() else {
            return;
        };
        self.load_preset_entry(cx, entry, None, Some(index));
    }

    pub(super) fn warp_to_galaxy_preset(&mut self, cx: &mut EventContext, index: usize) {
        self.ensure_galaxy_neighbors();
        let Some(star) = self.galaxy.borrow().neighbor(index).cloned() else {
            return;
        };
        let entry = library::PresetEntry {
            bank: star.bank,
            key: star.key,
            shadowed: false,
            name: star.name,
            source: star.source,
            tags: star.tags,
            fav: star.fav,
            brightness: star.brightness,
            last_used: None,
        };
        self.load_preset_entry(cx, entry, Some((star.world_pos, star.color)), None);
    }

    fn step_preset(&mut self, cx: &mut EventContext, down: bool) {
        let current = self.controls.setup.read();
        let name = self.browser.selected.as_deref().unwrap_or(&current.name);
        let entries = &self.browser.entries;
        let index = match entries.iter().position(|entry| entry.key == name) {
            Some(i) if down => Some(i + 1),
            Some(i) => i.checked_sub(1),
            None if down => Some(0),
            None => entries.len().checked_sub(1),
        };
        drop(current);
        if let Some(i) = index.filter(|&i| i < self.browser.entries.len()) {
            self.history.staged = Some(crate::program::Edit::sound(&self.controls));
            self.dirty.set(false);
            self.load_entry(cx, i);
            if self.dirty.get() {
                self.history.commit();
            }
            self.history.staged = None;
        }
    }

    pub(super) fn load_component(&mut self, cx: &mut EventContext, source: Program) {
        let mask = self.browser.load_parts;
        if mask == 0 {
            self.browser.status = Some("Enable a load part");
            return;
        }
        if mask == LOAD_ALL {
            self.restore_program(cx, source, true, true);
            return;
        }
        let mut p = Program::capture(&self.controls);
        let has = |bit: usize| (mask & (1 << bit)) != 0;
        for (channel, i) in DESTINATIONS.into_iter().enumerate() {
            let take = (has(0)
                && (channel < CHANNEL[CUTOFF]
                    || (INPUT_BASE..SYNC_DEPTH).contains(&i)
                    || i == IN_THRU_LEVEL
                    || (ORIGINAL_N..FX_EXT).contains(&i)
                    || (FX_END..EQ_END).contains(&i)
                    || (DRIFT..PLAYBACK).contains(&i)
                    || (NETWORK..=MATRIX_MIX).contains(&i)))
                || (has(1) && (CHANNEL[CUTOFF]..CHANNEL[ATTACK]).contains(&channel))
                || (has(2) && matches!(i, 13..=20 | 32..=41 | 182..=195 | 276..=279 | AMP_LINK..))
                || (has(3)
                    && (crate::effects::parameter(i).is_some() || (SHAPE..SHAPE + 9).contains(&i)))
                || (has(4) && (ORBIT..GRAIN).contains(&i))
                || (has(5)
                    && ((CURVE_Y..CORE_PAD).contains(&i)
                        || (BODY..DRIFT).contains(&i)
                        || matches!(i, 21..=26 | 47..=48)));
            if take {
                p.live.knobs[i] = source.live.knobs[i];
                for s in 0..SOURCES.len() {
                    p.live.depth[s][i] = source.live.depth[s][i];
                }
            }
        }
        if has(0) {
            p.setup.retrigger = source.setup.retrigger;
            p.design.input.aux_send = source.design.input.aux_send;
            p.design.bypass.noise = source.design.bypass.noise;
            p.design.bypass.osc_mod = source.design.bypass.osc_mod;
            p.design.offsets = source.design.offsets;
            p.library.tables = source.library.tables;
            p.library.clips = source.library.clips;
            p.library.engines = source.library.engines;
            p.library.input_bus = source.library.input_bus;
            p.library.noise_color = source.library.noise_color;
            p.library.rates = source.library.rates;
            p.library.bypass = source.library.bypass;
        }
        if has(1) {
            p.design.filter_post_drive = source.design.filter_post_drive;
            p.design.bypass.filters = source.design.bypass.filters;
        }
        if has(2) {
            p.design.amp_routing = source.design.amp_routing;
            p.design.lfos = source.design.lfos;
            p.design.curves = source.design.curves;
            p.design.generators = source.design.generators;
            p.design.gestures = source.design.gestures;
            p.macros = source.macros;
        }
        if has(5) {
            p.design.body_place = source.design.body_place;
            p.design.body_topology = source.design.body_topology;
            p.design.bypass.resonance = source.design.bypass.resonance;
            p.library.body = source.library.body;
        }
        if has(3) {
            p.design.order = source.design.order;
            p.design.chorus_mode = source.design.chorus_mode;
            for i in EQ_BASE..EQ_END {
                p.live.knobs[i] = source.live.knobs[i];
                for s in 0..SOURCES.len() {
                    p.live.depth[s][i] = source.live.depth[s][i];
                }
            }
        }
        if has(4) {
            p.bank = source.bank;
            p.library.snapshots = source.library.snapshots;
            p.routes = source.routes;
            p.design.pad = source.design.pad;
            p.design.scene_via = source.design.scene_via;
            p.design.scene = source.design.scene;
            p.cue = source.cue;
            p.morph = source.morph;
        } else {
            p.cue = LIVE;
            p.morph = [0.; SLOTS.len()];
        }
        self.restore_program(cx, p, true, has(4));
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

#[test]
fn live_editor_partial_load_keeps_the_selected_input_with_its_engine() {
    let monitor = Arc::<Monitor>::default();
    let keyboard = Rc::new(PlayableKeyboard::new(monitor.keyboard.clone(), || {}));
    let mut ui = Surface::new(Arc::default(), monitor, keyboard);
    let mut cx = Context::default();
    let entity = Element::new(&mut cx).entity();
    use nih_plug_vizia::{vizia::backend::BackendContext, widgets::RawParamEvent};
    let changes = Rc::new(std::cell::RefCell::new(Vec::new()));
    let observed = changes.clone();
    cx.add_global_listener(move |_, event| {
        event.map(|e: &RawParamEvent, _| {
            if let RawParamEvent::SetParameterNormalized(ptr, n) = e {
                observed.borrow_mut().push((*ptr, *n));
            }
        })
    });
    let mut ev = EventContext::new_with_current(&mut cx, entity);
    let mut source = Program::capture(&ui.controls);
    source.library.engines[2] = Kind::LiveCloud;
    source.library.input_bus[2] = 1;
    source.design.input.aux_send = crate::input::AuxSendSource::Pink;
    source.library.engines[0] = Kind::Basic;
    source.live.knobs[WAVE_X[0]] = 0.75;
    source.live.knobs[WAVE_Y[0]] = 0.42;
    source.live.knobs[OSC_TRACK[2]] = 0.;
    source.live.knobs[OSC_SYMMETRY[1]] = 0.25;
    source.setup.retrigger[1] = crate::performance::Retrigger::Hold;
    ui.browser.load_parts = 1;
    ui.load_component(&mut ev, source);
    let library = ui.controls.library.read();
    assert_eq!(library.engines[2], Kind::LiveCloud);
    assert_eq!(library.input_bus[2], 1);
    assert_eq!(library.engines[0], Kind::Basic);
    assert_eq!(
        ui.controls.setup.read().retrigger[1],
        crate::performance::Retrigger::Hold
    );
    assert_eq!(
        ui.controls.design.read().input.aux_send,
        crate::input::AuxSendSource::Pink
    );
    BackendContext::new_with_event_manager(&mut cx).process_events();
    for (key, expected) in [
        (WAVE_X[0], 0.75),
        (WAVE_Y[0], 0.42),
        (OSC_TRACK[2], 0.),
        (OSC_SYMMETRY[1], 0.25),
    ] {
        let ptr = ui.controls.live[CHANNEL[key]].knob.as_ptr();
        assert!(
            changes.borrow().contains(&(ptr, expected)),
            "{}",
            NAMES[key]
        );
    }
}

#[test]
fn preset_load_starts_staggered_scene_swap_with_previous_rows() {
    let monitor = Arc::<Monitor>::default();
    let keyboard = Rc::new(PlayableKeyboard::new(monitor.keyboard.clone(), || {}));
    let mut ui = Surface::new(Arc::default(), monitor, keyboard);
    let mut cx = Context::default();
    let entity = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, entity);

    let first_name = ui
        .controls
        .bank
        .read()
        .slots[0]
        .as_ref()
        .map(|s| s.name.clone())
        .unwrap_or_default();

    // Partial load without the Scenes part (bit 4) must not swap scene rows.
    ui.browser.load_parts = 1 << 1;
    ui.load_component(&mut ev, Program::shipped(1));
    assert!(ui.scene_swap.borrow().is_none());

    // Full preset load captures the outgoing scenes and arms animation.
    ui.browser.load_parts = LOAD_ALL;
    ui.load_component(&mut ev, Program::shipped(1));
    {
        let swap = ui.scene_swap.borrow();
        let active = swap.as_ref().expect("full preset load starts scene swap");
        assert_eq!(active.outgoing(0).name, first_name);
    }
    assert!(ui.animating.get());

    // Immediate second preset load preserves outgoing rows that have not exited yet.
    ui.load_component(&mut ev, Program::shipped(2));
    {
        let swap = ui.scene_swap.borrow();
        let active = swap.as_ref().expect("chained preset load keeps scene swap");
        assert_eq!(active.outgoing(0).name, first_name);
    }
}

#[test]
fn background_24khz_scene_measurer_updates_browser_metadata_without_blocking() {
    let mut measurer = SceneMeasurer::default();
    let ready = measurer.ready_flag();
    let mut browser = Browser::default();
    browser.root = None;
    let program = Program::shipped(0);
    measurer.enqueue("TestMeasured".into(), Some(12345), program);

    let start = std::time::Instant::now();
    let mut result = None;
    while start.elapsed() < std::time::Duration::from_secs(15) {
        if let Some(m) = measurer.try_recv() {
            result = Some(m);
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let measured = result.expect("background 24 kHz measurement finished");
    assert!(ready.load(Ordering::Acquire));
    assert!(measured.measured.brightness.is_finite());
    assert!((0. ..=1.).contains(&measured.measured.brightness));
    assert!(measured.measured.scenes.iter().any(Option::is_some));

    browser.apply_measurement(measured);
    let meta = browser
        .catalog
        .get("TestMeasured")
        .expect("measurement written to catalog");
    assert!(meta.brightness.is_some());
    assert!(meta.acoustic_scenes.is_some());
}
