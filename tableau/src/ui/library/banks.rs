//! A named user bank is one real directory directly under Presets.
//! Relative keys keep favourites and tags independent of the installation path.
use super::*;
use crate::program;

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub(in crate::ui) enum PresetBank {
    #[default]
    All,
    Recents,
    Favourites,
    Factory(&'static str),
    User,
    Folder(String),
}

impl PresetBank {
    pub(in crate::ui) fn label(&self) -> &str {
        match self {
            Self::All => "All galaxies",
            Self::Recents => "Recents",
            Self::Favourites => "Favourites",
            Self::Factory(name) => name,
            Self::User => "User presets",
            Self::Folder(name) => name,
        }
    }

    pub(in crate::ui) fn short_label(&self) -> &str {
        match self {
            Self::All => "All",
            Self::Recents => "Recents",
            Self::Favourites => "Favs",
            Self::Factory(name) => name,
            Self::User => "User",
            Self::Folder(name) => name,
        }
    }

    pub(in crate::ui) fn menu_label(&self) -> String {
        match self {
            Self::Folder(name) => format!("User / {name}"),
            _ => self.label().to_owned(),
        }
    }

    pub(super) fn key(&self, name: &str) -> String {
        match self {
            Self::Folder(folder) => format!("{folder}/{name}"),
            _ => name.to_owned(),
        }
    }

    // A vanished bank must never silently redirect a write to a different bank.
    pub(super) fn destination(&self, root: &Path) -> Result<PathBuf, &'static str> {
        match self {
            Self::Folder(folder) => {
                let path = root.join(folder);
                if !path.symlink_metadata().is_ok_and(|m| m.is_dir()) {
                    return Err("Galaxy unavailable");
                }
                Ok(path)
            }
            _ => Ok(root.to_owned()),
        }
    }

    pub(super) fn create(root: &Path, name: &str) -> Result<Self, &'static str> {
        let name = name.trim();
        if !program::valid_name(name) {
            return Err("Invalid galaxy name");
        }
        fs::create_dir_all(root).map_err(|_| "Preset folder unavailable")?;
        fs::create_dir(root.join(name)).map_err(|e| match e.kind() {
            std::io::ErrorKind::AlreadyExists => "Galaxy already exists",
            _ => "Cannot create galaxy",
        })?;
        Ok(Self::Folder(name.to_owned()))
    }
}

impl Browser {
    pub(super) fn discover(&mut self, root: Option<&Path>) -> Vec<PresetEntry> {
        let mut banks = vec![
            PresetBank::All,
            PresetBank::Recents,
            PresetBank::Favourites,
        ];
        for preset in &program::SHIPPED {
            let bank = PresetBank::Factory(preset.bank);
            if !banks.contains(&bank) {
                banks.push(bank);
            }
        }
        banks.push(PresetBank::User);
        let mut entries = Vec::new();
        let mut overrides = HashSet::new();
        let mut dirty_index = false;
        if let Some(root) = root {
            let mut folders = Vec::new();
            if let Ok(children) = fs::read_dir(root) {
                for child in children.flatten() {
                    if child.file_type().is_ok_and(|t| t.is_dir()) {
                        if let Ok(name) = child.file_name().into_string() {
                            if !name.starts_with('.') {
                                folders.push(name);
                            }
                        }
                    }
                }
            }
            folders.sort_by_cached_key(|s| s.to_lowercase());
            banks.extend(folders.into_iter().map(PresetBank::Folder));
            for bank in &banks {
                if !matches!(bank, PresetBank::User | PresetBank::Folder(_)) {
                    continue;
                }
                let files = bank.destination(root).and_then(|path| program::list(&path));
                match files {
                    Err(message) => self.status = Some(message),
                    Ok(paths) => {
                        for path in paths {
                            let name = path
                                .file_stem()
                                .unwrap_or_default()
                                .to_string_lossy()
                                .into_owned();
                            let key = bank.key(&name);
                            if *bank == PresetBank::User {
                                overrides.insert(name.to_lowercase());
                            }
                            let (tags, fav) = self.meta_for(&key);
                            let (brightness, updated) =
                                self.cached_file_brightness(&key, &path);
                            dirty_index |= updated;
                            let last_used = self.catalog.get(&key).and_then(|m| m.last_used);
                            entries.push(PresetEntry {
                                name,
                                key,
                                shadowed: false,
                                bank: bank.clone(),
                                source: PresetSource::File(path),
                                tags,
                                fav,
                                brightness,
                                last_used,
                            });
                        }
                    }
                }
            }
            if dirty_index {
                let _ = self.persist_index(root);
            }
        }
        self.banks = banks;
        if !self.banks.contains(&self.bank) {
            self.bank = PresetBank::All;
        }
        for (idx, shipped) in program::SHIPPED.iter().enumerate() {
            // Flat user files retain the browser's usual precedence in All.
            // The factory bank itself always gives access to the original.
            let (tags, fav) = self.meta_for(shipped.name);
            let brightness = program::shipped_brightness(idx);
            let last_used = self.catalog.get(shipped.name).and_then(|m| m.last_used);
            entries.push(PresetEntry {
                name: shipped.name.to_owned(),
                key: shipped.name.to_owned(),
                shadowed: overrides.contains(&shipped.name.to_lowercase()),
                bank: PresetBank::Factory(shipped.bank),
                source: PresetSource::Shipped(idx),
                tags,
                fav,
                brightness,
                last_used,
            });
        }
        entries
    }

    pub(in crate::ui) fn entries_for_bank(&self, bank: &PresetBank) -> Vec<PresetEntry> {
        let mut out: Vec<PresetEntry> = match bank {
            PresetBank::All => self.all.iter().filter(|e| !e.shadowed).cloned().collect(),
            PresetBank::Recents => {
                let mut recents: Vec<PresetEntry> = self
                    .all
                    .iter()
                    .filter(|e| !e.shadowed && e.last_used.is_some())
                    .cloned()
                    .collect();
                recents.sort_by(|a, b| {
                    b.last_used
                        .unwrap_or(0)
                        .cmp(&a.last_used.unwrap_or(0))
                        .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
                });
                recents.truncate(48);
                recents
            }
            PresetBank::Favourites => self
                .all
                .iter()
                .filter(|e| !e.shadowed && e.fav)
                .cloned()
                .collect(),
            _ => self
                .all
                .iter()
                .filter(|e| &e.bank == bank)
                .cloned()
                .collect(),
        };
        if out.is_empty() && matches!(bank, PresetBank::Recents | PresetBank::Favourites) {
            return out;
        }
        if *bank != PresetBank::Recents {
            out.sort_by_cached_key(|e| e.name.to_lowercase());
        }
        out
    }

    /// Pick a preset from `bank` whose bank-relative normalized brightness matches `target` (`0.0` = darkest .. `1.0` = brightest).
    pub(in crate::ui) fn pick_preset_by_brightness(
        &self,
        bank: &PresetBank,
        target: f32,
    ) -> Option<(PresetEntry, f32)> {
        let mut items = self.entries_for_bank(bank);
        if items.is_empty() {
            return None;
        }
        items.sort_by(|a, b| {
            a.brightness
                .total_cmp(&b.brightness)
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        });
        let n = items.len();
        if n == 1 {
            let entry = items.into_iter().next()?;
            let b = entry.brightness;
            return Some((entry, b));
        }
        let target = target.clamp(0., 1.);
        // Blend rank position (70%) and absolute span (30%) so low keys always reach
        // the darkest presets and high keys always reach the brightest presets cleanly.
        let min_b = items.first().map_or(0., |e| e.brightness);
        let max_b = items.last().map_or(1., |e| e.brightness);
        let span = (max_b - min_b).max(1e-4);
        let mut best_idx = 0usize;
        let mut best_dist = f32::INFINITY;
        for (i, e) in items.iter().enumerate() {
            let rank = i as f32 / (n - 1) as f32;
            let abs_norm = ((e.brightness - min_b) / span).clamp(0., 1.);
            let score = 0.70 * rank + 0.30 * abs_norm;
            let d = (score - target).abs();
            if d < best_dist {
                best_dist = d;
                best_idx = i;
            }
        }
        let entry = items.swap_remove(best_idx);
        let norm = ((entry.brightness - min_b) / span).clamp(0., 1.);
        Some((entry, norm))
    }

    pub(in crate::ui) fn normalized_brightness_ticks(&self, bank: &PresetBank) -> Vec<(f32, String)> {
        let mut items = self.entries_for_bank(bank);
        if items.is_empty() {
            return Vec::new();
        }
        items.sort_by(|a, b| a.brightness.total_cmp(&b.brightness));
        let n = items.len();
        let min_b = items.first().map_or(0., |e| e.brightness);
        let max_b = items.last().map_or(1., |e| e.brightness);
        let span = (max_b - min_b).max(1e-4);
        items
            .into_iter()
            .enumerate()
            .map(|(i, e)| {
                let pos = if n == 1 {
                    0.5
                } else {
                    let rank = i as f32 / (n - 1) as f32;
                    let abs_norm = ((e.brightness - min_b) / span).clamp(0., 1.);
                    (0.70 * rank + 0.30 * abs_norm).clamp(0., 1.)
                };
                (pos, e.name)
            })
            .collect()
    }

    pub(in crate::ui) fn choose_bank(&mut self, index: usize) {
        if let Some(bank) = self.banks.get(index) {
            self.bank = bank.clone();
            self.first = 0;
            self.status = None;
            self.tag_target = None;
            self.filter();
        }
    }

    pub(super) fn reveal_file(&mut self, bank: PresetBank, name: &str) {
        self.bank = bank;
        self.tag_target = None;
        self.query.clear();
        self.filter_tags = 0;
        self.fav_only = false;
        self.refresh();
        let key = self.bank.key(name);
        self.first = self
            .entries
            .iter()
            .position(|e| e.key == key)
            .unwrap_or(0)
            .min(self.entries.len().saturating_sub(PRESET_ROWS));
        self.selected = Some(key);
    }
}
