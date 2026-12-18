//! Preferences (BUILD_PLAN §8.2, §10): what the left panel's Filters list remembers between sessions:
//! each filter's default look (the bookmark), favourite filters and looks, and recently used looks; and
//! the file choices (recent files, Quick Export, keep running in the notification area).
//! Saved as `prefs.json` in the config folder (`ProjectDirs("org", "colorazo", "Colorazo")`).

use colorazo_core::FilterKind;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Number of looks remembered for "Recently used".
pub const MAX_RECENT_LOOKS: usize = 20;
/// Number of files in File › Open Recent.
pub const MAX_RECENT_FILES: usize = 10;

/// File format of Quick Export (File › Export As).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ExportFormat {
    Tiff8,
    #[default]
    Tiff16,
    Jpeg,
}

impl ExportFormat {
    pub const ALL: [ExportFormat; 3] = [
        ExportFormat::Jpeg,
        ExportFormat::Tiff8,
        ExportFormat::Tiff16,
    ];

    pub fn ext(self) -> &'static str {
        match self {
            ExportFormat::Jpeg => "jpg",
            _ => "tif",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            ExportFormat::Tiff8 => "TIFF 8-bit",
            ExportFormat::Tiff16 => "TIFF 16-bit",
            ExportFormat::Jpeg => "JPEG",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Prefs {
    /// Filter id → index of its default look (0-based; missing = the first look).
    pub default_looks: BTreeMap<String, usize>,
    /// Favourite filters (ids).
    pub favorite_filters: Vec<String>,
    /// Favourite looks (`<filter id>:<look index>`).
    pub favorite_looks: Vec<String>,
    /// Recently used looks, most recent first (`<filter id>:<look index>`).
    pub recent_looks: Vec<String>,
    /// "Don't ask again" in the question before deleting a local adjustment.
    pub skip_local_delete_confirm: bool,
    /// File › Open Recent, most recent first.
    pub recent_files: Vec<PathBuf>,
    /// Quick Export: JPEG quality 1..100.
    pub jpeg_quality: u8,
    /// Quick Export folder; `None` = next to the original.
    pub export_folder: Option<PathBuf>,
    /// Closing the window keeps Colorazo running in the notification area (hotkey stays active).
    pub keep_in_tray: bool,
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            default_looks: BTreeMap::new(),
            favorite_filters: Vec::new(),
            favorite_looks: Vec::new(),
            recent_looks: Vec::new(),
            skip_local_delete_confirm: false,
            recent_files: Vec::new(),
            jpeg_quality: 90,
            export_folder: None,
            keep_in_tray: false,
        }
    }
}

/// The config folder (prefs, library).
pub fn config_dir() -> PathBuf {
    match directories::ProjectDirs::from("org", "colorazo", "Colorazo") {
        Some(d) => d.config_dir().to_path_buf(),
        None => std::env::temp_dir().join("Colorazo"),
    }
}

/// Key of one look of a filter.
pub fn look_key(kind: FilterKind, look: usize) -> String {
    format!("{}:{look}", kind.id())
}

impl Prefs {
    /// Puts `p` at the top of File › Open Recent.
    pub fn add_recent_file(&mut self, p: PathBuf) {
        self.recent_files.retain(|r| r != &p);
        self.recent_files.insert(0, p);
        self.recent_files.truncate(MAX_RECENT_FILES);
    }

    pub fn path() -> PathBuf {
        config_dir().join("prefs.json")
    }

    /// Loads the preferences; a missing or damaged file gives the defaults.
    pub fn load() -> Self {
        Self::load_from(&Self::path())
    }

    pub fn load_from(p: &Path) -> Self {
        std::fs::read_to_string(p)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) -> anyhow::Result<()> {
        self.save_to(&Self::path())
    }

    pub fn save_to(&self, p: &Path) -> anyhow::Result<()> {
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d)?;
        }
        let tmp = p.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_string_pretty(self)?)?;
        std::fs::rename(&tmp, p)?;
        Ok(())
    }

    /// The look a click on the filter's name adds (§8.2 "Default look").
    pub fn default_look(&self, kind: FilterKind) -> usize {
        let n = self.default_looks.get(kind.id()).copied().unwrap_or(0);
        if n < kind.info().looks.len().max(1) {
            n
        } else {
            0
        }
    }

    /// Makes look `n` the default of `kind` (the first look is stored as "no entry").
    pub fn set_default_look(&mut self, kind: FilterKind, n: usize) {
        if n == 0 {
            self.default_looks.remove(kind.id());
        } else {
            self.default_looks.insert(kind.id().to_string(), n);
        }
    }

    pub fn is_favorite_filter(&self, kind: FilterKind) -> bool {
        self.favorite_filters.iter().any(|k| k == kind.id())
    }

    pub fn toggle_favorite_filter(&mut self, kind: FilterKind) {
        toggle(&mut self.favorite_filters, kind.id());
    }

    pub fn is_favorite_look(&self, kind: FilterKind, n: usize) -> bool {
        let k = look_key(kind, n);
        self.favorite_looks.contains(&k)
    }

    pub fn toggle_favorite_look(&mut self, kind: FilterKind, n: usize) {
        toggle(&mut self.favorite_looks, &look_key(kind, n));
    }

    /// Remembers that look `n` of `kind` was used.
    pub fn mark_look_used(&mut self, kind: FilterKind, n: usize) {
        let k = look_key(kind, n);
        self.recent_looks.retain(|x| *x != k);
        self.recent_looks.insert(0, k);
        self.recent_looks.truncate(MAX_RECENT_LOOKS);
    }

    pub fn is_recent_look(&self, kind: FilterKind, n: usize) -> bool {
        let k = look_key(kind, n);
        self.recent_looks.contains(&k)
    }
}

fn toggle(v: &mut Vec<String>, key: &str) {
    if let Some(i) = v.iter().position(|k| k == key) {
        v.remove(i);
    } else {
        v.push(key.to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_look_survives_a_restart() {
        let dir = std::env::temp_dir().join(format!("colorazo-prefs-{}", std::process::id()));
        let path = dir.join("prefs.json");
        let mut p = Prefs::default();
        assert_eq!(p.default_look(FilterKind::Vignette), 0);
        p.set_default_look(FilterKind::Vignette, 2);
        p.toggle_favorite_look(FilterKind::Vignette, 1);
        p.mark_look_used(FilterKind::Fog, 0);
        p.save_to(&path).unwrap();
        let back = Prefs::load_from(&path);
        assert_eq!(back, p);
        assert_eq!(back.default_look(FilterKind::Vignette), 2);
        assert!(back.is_favorite_look(FilterKind::Vignette, 1));
        assert!(back.is_recent_look(FilterKind::Fog, 0));
        // Back to the first look: no entry is stored.
        let mut p = back;
        p.set_default_look(FilterKind::Vignette, 0);
        assert!(p.default_looks.is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_out_of_range_default_falls_back_to_the_first_look() {
        let mut p = Prefs::default();
        p.default_looks.insert(FilterKind::Fog.id().into(), 999);
        assert_eq!(p.default_look(FilterKind::Fog), 0);
    }
}
