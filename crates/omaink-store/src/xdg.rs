//! XDG base-directory split for the app. Per spec, a *relative* XDG env
//! value is invalid and must be ignored in favor of the default.
//!
//! - config  (`~/.config/omaink`): settings the user may edit/sync
//! - state   (`~/.local/state/omaink`): window geometry, last note, last-good theme
//! - cache   (`~/.cache/omaink`): thumbnails, disposable
//! - user documents (default `~/Documents/OmaInk`): the notebooks root —
//!   user-owned files, never under `.local/share`, preserved on uninstall.

use std::path::{Path, PathBuf};

fn base(env_key: &str, home_rel_default: &str) -> PathBuf {
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/"));
    match std::env::var_os(env_key).map(PathBuf::from) {
        Some(p) if p.is_absolute() => p,
        _ => home.join(home_rel_default),
    }
}

pub fn config_dir() -> PathBuf {
    base("XDG_CONFIG_HOME", ".config").join("omaink")
}

pub fn state_dir() -> PathBuf {
    base("XDG_STATE_HOME", ".local/state").join("omaink")
}

pub fn cache_dir() -> PathBuf {
    base("XDG_CACHE_HOME", ".cache").join("omaink")
}

/// The app was called OmaScratch before; its folders used that name.
const LEGACY_NAME: &str = "omascratch";

fn copy_tree(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let dest = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_tree(&entry.path(), &dest)?;
        } else {
            std::fs::copy(entry.path(), &dest)?;
        }
    }
    Ok(())
}

/// One-time migration from the OmaScratch-era config and state folders:
/// copied (never moved), so the originals stay recoverable. Skipped once the
/// new folder exists. The cache is rebuilt instead. Returns what was copied.
pub fn migrate_legacy_dirs() -> Vec<PathBuf> {
    let mut copied = Vec::new();
    for (new, env_key, rel) in [
        (config_dir(), "XDG_CONFIG_HOME", ".config"),
        (state_dir(), "XDG_STATE_HOME", ".local/state"),
    ] {
        let old = base(env_key, rel).join(LEGACY_NAME);
        if !new.exists() && old.is_dir() && copy_tree(&old, &new).is_ok() {
            copied.push(new);
        }
    }
    copied
}

pub fn default_notebooks_root() -> PathBuf {
    // XDG user dirs would need parsing user-dirs.dirs; Documents is the
    // conventional default and the setting below can override it.
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/"));
    home.join("Documents").join("OmaInk")
}

/// App settings (config dir, TOML, versioned).
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Settings {
    pub schema: u32,
    /// Where notebooks live. Point a sync client at this folder.
    pub notebooks_root: PathBuf,
    /// Pen & ink preferences (absent in older files → defaults).
    #[serde(default)]
    pub ink: InkSettings,
    /// Defaults for newly created notes.
    #[serde(default)]
    pub page: PageDefaults,
    #[serde(default)]
    pub appearance: AppearanceSettings,
    #[serde(default)]
    pub general: GeneralSettings,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            schema: 1,
            notebooks_root: default_notebooks_root(),
            ink: InkSettings::default(),
            page: PageDefaults::default(),
            appearance: AppearanceSettings::default(),
            general: GeneralSettings::default(),
        }
    }
}

/// What opens when the app starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OnLaunch {
    #[default]
    LastNote,
    NewNote,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct GeneralSettings {
    pub on_launch: OnLaunch,
}

/// The note open when the app last closed (state dir, per machine).
pub fn load_last_note(state_dir: &Path) -> Option<PathBuf> {
    let text = std::fs::read_to_string(state_dir.join("last-note")).ok()?;
    let p = PathBuf::from(text.trim());
    p.is_file().then_some(p)
}

pub fn save_last_note(state_dir: &Path, note: &Path) {
    let _ = std::fs::create_dir_all(state_dir);
    let _ = crate::atomic::atomic_write(&state_dir.join("last-note"), note.to_string_lossy().as_bytes());
}

/// Which page the canvas shows normally (the toolbar's invert button still
/// flips it).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PageColor {
    /// Dark page on dark themes, white page on light themes.
    Theme,
    /// Always a white page (the default).
    #[default]
    Light,
    /// Always a dark page.
    Dark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct AppearanceSettings {
    pub page_color: PageColor,
}

/// Defaults for newly created notes (existing notes keep their own).
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct PageDefaults {
    pub background: omaink_core::PageBackground,
    /// Text size for new text boxes.
    pub text_size: f64,
}

impl Default for PageDefaults {
    fn default() -> Self {
        Self { background: omaink_core::PageBackground::default(), text_size: 18.0 }
    }
}

/// How pen pressure maps to stroke width (applied as samples arrive).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PressureCurve {
    /// Light touch already gives a thick line.
    Soft,
    #[default]
    Normal,
    /// Needs a firmer press for a thick line.
    Firm,
}

impl PressureCurve {
    /// Exponent applied to normalized pressure (p^γ).
    pub fn gamma(self) -> f64 {
        match self {
            PressureCurve::Soft => 0.6,
            PressureCurve::Normal => 1.0,
            PressureCurve::Firm => 1.6,
        }
    }
}

/// How strongly strokes are smoothed when drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Smoothing {
    Light,
    #[default]
    Normal,
    Strong,
}

/// What the pen's side (barrel) button does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SideButton {
    /// Hold for the eraser; releasing (or lifting the pen out of range)
    /// returns to the previous tool.
    #[default]
    Eraser,
    /// Click to switch to the eraser, click again to switch back.
    Toggle,
    /// Ignored.
    Off,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct InkSettings {
    pub pressure: PressureCurve,
    pub smoothing: Smoothing,
    pub side_button: SideButton,
    /// Mouse and touch draw (true) or only pan (false).
    pub mouse_draws: bool,
}

impl Default for InkSettings {
    fn default() -> Self {
        Self {
            pressure: PressureCurve::Normal,
            smoothing: Smoothing::Normal,
            side_button: SideButton::Eraser,
            mouse_draws: true,
        }
    }
}

impl Settings {
    pub fn load_or_default(config_dir: &Path) -> Self {
        let path = config_dir.join("settings.toml");
        match std::fs::read_to_string(&path) {
            Ok(text) => toml::from_str(&text).unwrap_or_else(|_| {
                // Malformed settings: fall back to defaults but never
                // overwrite the user's file behind their back.
                Self::default()
            }),
            Err(_) => Self::default(),
        }
    }

    /// True once the user has picked (or accepted) a notebooks folder:
    /// a settings file exists.
    pub fn exists(config_dir: &Path) -> bool {
        config_dir.join("settings.toml").exists()
    }

    pub fn save(&self, config_dir: &Path) -> crate::error::Result<()> {
        std::fs::create_dir_all(config_dir)
            .map_err(|e| crate::error::StoreError::io(config_dir, e))?;
        let path = config_dir.join("settings.toml");
        let text = toml::to_string_pretty(self)
            .map_err(|e| crate::error::StoreError::corrupt(&path, e.to_string()))?;
        crate::atomic::atomic_write(&path, text.as_bytes())
    }
}

/// Per-viewer UI state (collapsed folders, …). Lives in the XDG state dir,
/// never in the synced notebooks tree.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ViewState {
    #[serde(default)]
    pub collapsed_folders: Vec<uuid::Uuid>,
}

impl ViewState {
    pub fn load(state_dir: &Path) -> Self {
        std::fs::read_to_string(state_dir.join("view.json"))
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, state_dir: &Path) -> crate::error::Result<()> {
        std::fs::create_dir_all(state_dir)
            .map_err(|e| crate::error::StoreError::io(state_dir, e))?;
        let path = state_dir.join("view.json");
        let bytes = serde_json::to_vec_pretty(self)
            .map_err(|e| crate::error::StoreError::corrupt(&path, e.to_string()))?;
        crate::atomic::atomic_write(&path, &bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn view_state_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let id = uuid::Uuid::now_v7();
        let vs = ViewState { collapsed_folders: vec![id] };
        vs.save(dir.path()).unwrap();
        let back = ViewState::load(dir.path());
        assert_eq!(back.collapsed_folders, vec![id]);
        // Missing file → default (empty), not an error.
        let empty = ViewState::load(tempfile::tempdir().unwrap().path());
        assert!(empty.collapsed_folders.is_empty());
    }

    #[test]
    fn settings_roundtrip_and_malformed_fallback() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = Settings::default();
        s.notebooks_root = PathBuf::from("/tmp/nb");
        s.save(dir.path()).unwrap();
        let back = Settings::load_or_default(dir.path());
        assert_eq!(back.notebooks_root, PathBuf::from("/tmp/nb"));

        std::fs::write(dir.path().join("settings.toml"), "not = [valid").unwrap();
        let fallback = Settings::load_or_default(dir.path());
        assert_eq!(fallback.notebooks_root, default_notebooks_root());
    }
}

/// Check a folder chosen as the notebooks root: it must be writable and must
/// not be one of the app's own config/state/cache folders, or inside the
/// `current` notebooks root (a notebook folder is not a root).
pub fn validate_notebooks_root(path: &Path, current: Option<&Path>) -> Result<(), String> {
    if !path.is_absolute() {
        return Err("Choose a full folder path.".into());
    }
    let canon = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    let target = canon(path);
    for (dir, what) in [(config_dir(), "settings"), (state_dir(), "app state"), (cache_dir(), "cache")] {
        if target.starts_with(canon(&dir)) {
            return Err(format!("That folder is inside OmaInk's {what} folder; choose somewhere else."));
        }
    }
    if let Some(cur) = current {
        let cur = canon(cur);
        if target != cur && target.starts_with(&cur) {
            return Err("That folder is inside your current notebooks folder; choose the folder that holds your notebooks.".into());
        }
    }
    std::fs::create_dir_all(&target).map_err(|e| format!("Can't create that folder: {e}"))?;
    let probe = target.join(".omaink-write-test");
    std::fs::write(&probe, b"ok").map_err(|e| format!("Can't write to that folder: {e}"))?;
    let _ = std::fs::remove_file(&probe);
    Ok(())
}

#[cfg(test)]
mod root_tests {
    use super::*;

    #[test]
    fn old_settings_files_get_ink_defaults() {
        let s: Settings = toml::from_str("schema = 1\nnotebooks_root = \"/x\"\n").unwrap();
        assert_eq!(s.ink, InkSettings::default());
        let mut s2 = s.clone();
        s2.ink.pressure = PressureCurve::Firm;
        s2.ink.mouse_draws = false;
        let back: Settings = toml::from_str(&toml::to_string_pretty(&s2).unwrap()).unwrap();
        assert_eq!(back.ink, s2.ink);
    }

    #[test]
    fn last_note_round_trip_ignores_missing_files() {
        let tmp = tempfile::tempdir().unwrap();
        let note = tmp.path().join("a.omanote");
        std::fs::write(&note, b"x").unwrap();
        save_last_note(tmp.path(), &note);
        assert_eq!(load_last_note(tmp.path()), Some(note.clone()));
        std::fs::remove_file(&note).unwrap();
        assert_eq!(load_last_note(tmp.path()), None, "deleted note is not reopened");
    }

    #[test]
    fn legacy_dirs_are_copied_once() {
        let tmp = tempfile::tempdir().unwrap();
        let cfg = tmp.path().join("cfg");
        std::fs::create_dir_all(cfg.join(LEGACY_NAME).join("sub")).unwrap();
        std::fs::write(cfg.join(LEGACY_NAME).join("settings.toml"), "schema = 1").unwrap();
        std::fs::write(cfg.join(LEGACY_NAME).join("sub/x"), "y").unwrap();
        let new = cfg.join("omaink");
        copy_tree(&cfg.join(LEGACY_NAME), &new).unwrap();
        assert_eq!(std::fs::read_to_string(new.join("settings.toml")).unwrap(), "schema = 1");
        assert_eq!(std::fs::read_to_string(new.join("sub/x")).unwrap(), "y");
        assert!(cfg.join(LEGACY_NAME).join("settings.toml").exists(), "original kept");
    }

    #[test]
    fn notebooks_root_validation() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("Notes");
        assert!(validate_notebooks_root(&root, None).is_ok(), "creatable, writable folder");
        assert!(root.is_dir() && !root.join(".omaink-write-test").exists(), "probe cleaned up");
        let inner = root.join("My Notebook");
        assert!(validate_notebooks_root(&inner, Some(&root)).is_err(), "inside current root");
        assert!(validate_notebooks_root(&root, Some(&root)).is_ok(), "same folder is fine");
        assert!(validate_notebooks_root(Path::new("relative/dir"), None).is_err());
        assert!(validate_notebooks_root(&config_dir().join("x"), None).is_err(), "app config folder");
    }
}
