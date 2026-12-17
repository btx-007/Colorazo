//! Soft Focus · `soft_focus` (BUILD_PLAN §6.6).

use super::controls::{slider, Control};
use super::*;
use serde::{Deserialize, Serialize};

/// How the soft image is made.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Method {
    /// A plain blur.
    #[default]
    Blur,
    /// Light spreads, darks stay (`max(p, blur)`).
    Spread,
    /// Two blur sizes mixed.
    Double,
}

pub const DIFFUSED_DETAIL_RANGE: Range = pct(55.0);
pub const STRENGTH_RANGE: Range = pct(80.0);
pub const SHADOWS_RANGE: Range = PCT_RANGE;
pub const HIGHLIGHTS_RANGE: Range = pct(10.0);

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub method: Method,
    pub diffused_detail: f32,
    pub strength: f32,
    pub brightness: f32,
    pub shadows: f32,
    pub highlights: f32,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            method: Method::Blur,
            diffused_detail: DIFFUSED_DETAIL_RANGE.default,
            strength: STRENGTH_RANGE.default,
            brightness: SIGNED_RANGE.default,
            shadows: SHADOWS_RANGE.default,
            highlights: HIGHLIGHTS_RANGE.default,
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        self.diffused_detail = DIFFUSED_DETAIL_RANGE.clamp(self.diffused_detail);
        self.strength = STRENGTH_RANGE.clamp(self.strength);
        self.brightness = SIGNED_RANGE.clamp(self.brightness);
        self.shadows = SHADOWS_RANGE.clamp(self.shadows);
        self.highlights = HIGHLIGHTS_RANGE.clamp(self.highlights);
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    Control::Choice {
        key: "method",
        label: "Method",
        options: &[("blur", "Blur"), ("spread", "Spread"), ("double", "Double")],
    },
    slider("diffused_detail", "Diffused Detail", DIFFUSED_DETAIL_RANGE),
    slider("strength", "Strength", STRENGTH_RANGE),
    slider("brightness", "Brightness", SIGNED_RANGE),
    slider("shadows", "Shadows", SHADOWS_RANGE),
    slider("highlights", "Highlights", HIGHLIGHTS_RANGE),
];
