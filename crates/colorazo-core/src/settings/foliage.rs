//! Foliage · `foliage` (BUILD_PLAN §6.27).

use super::controls::{slider, Control};
use super::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Method {
    #[default]
    Enhance,
    Deepen,
    Golden,
}

pub const FOLIAGE_RANGE: Range = pct(50.0);
/// 50 = no change; above toward yellow-green, below toward blue-green, %.
pub const LEAF_COLORS_RANGE: Range = pct(50.0);

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub method: Method,
    pub foliage: f32,
    pub leaf_colors: f32,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            method: Method::Enhance,
            foliage: FOLIAGE_RANGE.default,
            leaf_colors: LEAF_COLORS_RANGE.default,
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        self.foliage = FOLIAGE_RANGE.clamp(self.foliage);
        self.leaf_colors = LEAF_COLORS_RANGE.clamp(self.leaf_colors);
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    Control::Choice {
        key: "method",
        label: "Method",
        options: &[
            ("enhance", "Enhance"),
            ("deepen", "Deepen"),
            ("golden", "Golden"),
        ],
    },
    slider("foliage", "Foliage", FOLIAGE_RANGE),
    slider("leaf_colors", "Leaf Colors", LEAF_COLORS_RANGE),
];
