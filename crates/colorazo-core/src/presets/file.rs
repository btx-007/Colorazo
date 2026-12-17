//! Preset file format (BUILD_PLAN §8.1): the JSON written by Save Preset and Export, read by Import.
//!
//! ```json
//! { "format": "colorazo-preset", "version": 1, "id": "u-1a2b", "name": "My Look",
//!   "categories": ["custom"], "include_local": true, "settings": { "stack": [ ... ] } }
//! ```

use crate::stack::Settings;
use alloc::string::String;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

/// Value of the `format` field.
pub const PRESET_FORMAT: &str = "colorazo-preset";
/// Current `version`.
pub const PRESET_VERSION: u32 = 1;

/// Personal category every new preset goes to.
pub const CUSTOM: &str = "custom";
/// Personal category of imported presets.
pub const IMPORTED: &str = "imported";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PresetFile {
    pub format: String,
    pub version: u32,
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub categories: Vec<String>,
    /// Whether applying the preset restores its filters' local adjustments (§7).
    #[serde(default = "yes")]
    pub include_local: bool,
    pub settings: Settings,
}

fn yes() -> bool {
    true
}

impl PresetFile {
    pub fn new(id: String, name: String, categories: Vec<String>, settings: Settings) -> Self {
        Self {
            format: PRESET_FORMAT.into(),
            version: PRESET_VERSION,
            id,
            name,
            categories,
            include_local: true,
            settings,
        }
    }

    /// True if the format tag is right and the version is one this build understands.
    pub fn is_supported(&self) -> bool {
        self.format == PRESET_FORMAT && self.version >= 1 && self.version <= PRESET_VERSION
    }

    /// What applying this preset gives: its stack, clamped, with local adjustments only when it was saved
    /// with `include_local`.
    pub fn settings_to_apply(&self) -> Settings {
        apply_preset(&self.settings, self.include_local)
    }
}

/// The stack a preset applies. Local adjustments belong to the preset's filters (§7), so a preset saved
/// without them applies its filters with none. Built-in presets have none either way.
pub fn apply_preset(preset: &Settings, include_local: bool) -> Settings {
    let mut s = preset.clone();
    if !include_local {
        for f in &mut s.stack {
            f.locals.clear();
        }
    }
    s.clamp();
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::presets::builtin::find;

    #[test]
    fn json_round_trip_keeps_the_stack() {
        let mut s = find("024").unwrap().build().unwrap();
        s.stack[1].opacity = 37.0;
        s.stack[0].collapsed = true;
        let f = PresetFile::new(
            "u1".into(),
            "Mine".into(),
            alloc::vec![CUSTOM.into()],
            s.clone(),
        );
        let json = serde_json::to_string(&f).unwrap();
        assert!(json.contains("\"colorazo-preset\""));
        let back: PresetFile = serde_json::from_str(&json).unwrap();
        assert!(back.is_supported());
        assert_eq!(back, f);
        assert_eq!(back.settings, s);
    }

    #[test]
    fn other_formats_are_not_supported() {
        let s = Settings::default();
        let mut f = PresetFile::new("u1".into(), "X".into(), Vec::new(), s);
        f.format = "silverazo-preset".into();
        assert!(!f.is_supported());
        f.format = PRESET_FORMAT.into();
        f.version = 2;
        assert!(!f.is_supported());
    }
}
