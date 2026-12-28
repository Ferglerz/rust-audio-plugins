//! A named user bank is one real directory directly under Presets.
//! Relative keys keep favourites and tags independent of the installation path.
use super::*;
use crate::program;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(in crate::ui) enum PresetBank {
    #[default]
    All,
    Factory(&'static str),
    User,
    Folder(String),
}

impl PresetBank {
    pub(in crate::ui) fn label(&self) -> &str {
        match self {
            Self::All => "All banks",
            Self::Factory(name) => name,
            Self::User => "User presets",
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
                    return Err("Bank unavailable");
                }
                Ok(path)
            }
            _ => Ok(root.to_owned()),
        }
    }

    pub(super) fn create(root: &Path, name: &str) -> Result<Self, &'static str> {
        let name = name.trim();
        if !program::valid_name(name) {
            return Err("Invalid bank name");
        }
        fs::create_dir_all(root).map_err(|_| "Preset folder unavailable")?;
        fs::create_dir(root.join(name)).map_err(|e| match e.kind() {
            std::io::ErrorKind::AlreadyExists => "Bank already exists",
            _ => "Cannot create bank",
        })?;
        Ok(Self::Folder(name.to_owned()))
    }
}

impl Browser {
    pub(super) fn discover(&mut self, root: Option<&Path>) -> Vec<PresetEntry> {
        let mut banks = vec![PresetBank::All];
        for preset in &program::SHIPPED {
            let bank = PresetBank::Factory(preset.bank);
            if !banks.contains(&bank) {
                banks.push(bank);
            }
        }
        banks.push(PresetBank::User);
        let mut entries = Vec::new();
        let mut overrides = HashSet::new();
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
                            entries.push(PresetEntry {
                                name,
                                key,
                                shadowed: false,
                                bank: bank.clone(),
                                source: PresetSource::File(path),
                                tags,
                                fav,
                            });
                        }
                    }
                }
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
            entries.push(PresetEntry {
                name: shipped.name.to_owned(),
                key: shipped.name.to_owned(),
                shadowed: overrides.contains(&shipped.name.to_lowercase()),
                bank: PresetBank::Factory(shipped.bank),
                source: PresetSource::Shipped(idx),
                tags,
                fav,
            });
        }
        entries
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
