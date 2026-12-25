use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicU8, Ordering},
        Mutex,
    },
    time::{Duration, Instant},
};

pub fn app_appearance_path(app_name: &str) -> Option<PathBuf> {
    #[cfg(target_os = "macos")]
    let base = PathBuf::from(std::env::var_os("HOME")?).join("Library/Application Support");
    #[cfg(target_os = "windows")]
    let base = PathBuf::from(std::env::var_os("APPDATA")?);
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|p| PathBuf::from(p).join(".config")))?;
    Some(base.join(app_name).join("appearance.txt"))
}

#[macro_export]
macro_rules! appearance_store {
    ($name:literal) => {
        $crate::appearance_store!(fn prefs() = $name);
    };
    ($vis:vis fn $fn_name:ident() = $name:literal) => {
        $vis fn $fn_name() -> &'static $crate::AppearanceStore {
            static PREFS: ::std::sync::OnceLock<$crate::AppearanceStore> =
                ::std::sync::OnceLock::new();
            PREFS.get_or_init(|| $crate::AppearanceStore::new($name))
        }
    };
}

/// UI-only appearance preference, separate from host/preset state.
pub struct AppearanceStore {
    app_name: &'static str,
    appearance: AtomicU8,
}

impl AppearanceStore {
    pub fn new(app_name: &'static str) -> Self {
        Self {
            app_name,
            appearance: AtomicU8::new(Appearance::read(app_name).to_u8()),
        }
    }

    pub fn mode(&self) -> Appearance {
        Appearance::from_u8(self.appearance.load(Ordering::Acquire))
    }

    pub fn label(&self) -> &'static str {
        self.mode().label()
    }

    /// Call from the editor thread, never from audio processing.
    pub fn light(&self) -> bool {
        self.mode().resolved() == Appearance::Light
    }

    pub fn toggle(&self) -> bool {
        let prev = self
            .appearance
            .fetch_update(Ordering::AcqRel, Ordering::Acquire, |raw| {
                Some(Appearance::from_u8(raw).next().to_u8())
            })
            .unwrap_or_else(|raw| raw);
        let next = Appearance::from_u8(prev).next();
        next.write(self.app_name);
        next.resolved() == Appearance::Light
    }
}

/// Cache system reads across editors; no worker survives a plugin unload.
/// Editors repaint regularly, so Auto follows changes within about a second.
fn system_appearance() -> Appearance {
    static CACHE: Mutex<Option<(Instant, Appearance)>> = Mutex::new(None);
    let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((checked, mode)) = *cache {
        if checked.elapsed() < Duration::from_secs(1) {
            return mode;
        }
    }
    let mode = match dark_light::detect() {
        Ok(dark_light::Mode::Light) => Appearance::Light,
        _ => Appearance::Dark,
    };
    *cache = Some((Instant::now(), mode));
    mode
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Appearance {
    #[default]
    Dark,
    Light,
    Auto,
}

impl Appearance {
    const fn to_u8(self) -> u8 {
        match self {
            Self::Dark => 0,
            Self::Light => 1,
            Self::Auto => 2,
        }
    }

    const fn from_u8(raw: u8) -> Self {
        match raw {
            1 => Self::Light,
            2 => Self::Auto,
            _ => Self::Dark,
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Dark => Self::Light,
            Self::Light => Self::Auto,
            Self::Auto => Self::Dark,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Dark => "DARK",
            Self::Light => "LIGHT",
            Self::Auto => "AUTO",
        }
    }

    /// Resolve Auto on the editor thread while keeping the saved choice intact.
    pub fn resolved(self) -> Self {
        if self == Self::Auto {
            system_appearance()
        } else {
            self
        }
    }

    pub fn read(app_name: &str) -> Self {
        let value = app_appearance_path(app_name).and_then(|p| std::fs::read_to_string(p).ok());
        Self::parse(value.as_deref().unwrap_or_default())
    }

    fn parse(value: &str) -> Self {
        match value.trim() {
            "light" => Self::Light,
            "auto" => Self::Auto,
            _ => Self::Dark,
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
            Self::Auto => "auto",
        }
    }

    pub fn write(self, app_name: &str) {
        if let Some(path) = app_appearance_path(app_name) {
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let _ = std::fs::write(path, format!("{}\n", self.as_str()));
        }
    }
}

#[cfg(test)]
mod appearance_tests {
    use super::Appearance;

    #[test]
    fn appearance_cycle_and_persistence_compatibility() {
        let mut mode = Appearance::Dark;
        for expected in [Appearance::Light, Appearance::Auto, Appearance::Dark] {
            mode = mode.next();
            assert_eq!(mode, expected);
            assert_eq!(Appearance::parse(&format!("{}\n", mode.as_str())), mode);
        }
        assert_eq!(Appearance::parse(""), Appearance::Dark);
        assert_eq!(Appearance::parse("unknown"), Appearance::Dark);
    }
}
