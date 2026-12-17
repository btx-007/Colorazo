//! Paper Toner · `paper_toner` (BUILD_PLAN §6.46). The toning list is the shared one of `azo-core`.

use super::controls::{slider, Control};
use super::*;
use alloc::string::{String, ToString};
use serde::{Deserialize, Serialize};

pub const STRENGTH_RANGE: Range = pct(60.0);
/// The default toning id.
pub const DEFAULT_TONER: &str = "sepia1";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    /// Id from `azo_core::presets::tonings::TONINGS`.
    pub toner: String,
    pub strength: f32,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            toner: DEFAULT_TONER.to_string(),
            strength: STRENGTH_RANGE.default,
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        self.strength = STRENGTH_RANGE.clamp(self.strength);
        // An unknown toning falls back to the default.
        match azo_core::presets::tonings::toning_by_name(&self.toner) {
            Some(t) => self.toner = t.id.to_string(),
            None => self.toner = DEFAULT_TONER.to_string(),
        }
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    Control::Custom {
        key: "toner",
        widget: "toning",
    },
    slider("strength", "Strength", STRENGTH_RANGE),
];
