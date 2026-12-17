//! Skin Smoothing · `skin` (BUILD_PLAN §6.19).

use super::controls::{slider, Control};
use super::*;
use serde::{Deserialize, Serialize};

pub const COLOR_REACH_RANGE: Range = pct(25.0);
pub const SMALL_DETAILS_RANGE: Range = pct(50.0);
pub const MEDIUM_DETAILS_RANGE: Range = pct(50.0);
pub const LARGE_DETAILS_RANGE: Range = PCT_RANGE;

/// Oklab (a, b) of the default skin colour, `hue_rgb(25°, 0.45)`.
pub fn default_skin() -> [f32; 2] {
    let [_, a, b] = crate::space::oklab(crate::space::hue_rgb(25.0, 0.45));
    [a, b]
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    /// Oklab (a, b) of the skin colour (colour picker).
    pub skin_color: [f32; 2],
    /// Pipette radius, screen pixels (UI).
    pub picker_radius: f32,
    pub color_reach: f32,
    pub small_details: f32,
    pub medium_details: f32,
    pub large_details: f32,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            skin_color: default_skin(),
            picker_radius: PICKER_RADIUS_RANGE.default,
            color_reach: COLOR_REACH_RANGE.default,
            small_details: SMALL_DETAILS_RANGE.default,
            medium_details: MEDIUM_DETAILS_RANGE.default,
            large_details: LARGE_DETAILS_RANGE.default,
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        if self.skin_color.iter().any(|v| !v.is_finite()) {
            self.skin_color = default_skin();
        }
        self.skin_color = self.skin_color.map(|v| v.clamp(-0.5, 0.5));
        self.picker_radius = PICKER_RADIUS_RANGE.clamp(self.picker_radius);
        self.color_reach = COLOR_REACH_RANGE.clamp(self.color_reach);
        self.small_details = SMALL_DETAILS_RANGE.clamp(self.small_details);
        self.medium_details = MEDIUM_DETAILS_RANGE.clamp(self.medium_details);
        self.large_details = LARGE_DETAILS_RANGE.clamp(self.large_details);
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    Control::Custom {
        key: "skin_color",
        widget: "skin_picker",
    },
    slider("picker_radius", "Picker Radius", PICKER_RADIUS_RANGE),
    slider("color_reach", "Color Reach", COLOR_REACH_RANGE),
    slider("small_details", "Small Details", SMALL_DETAILS_RANGE),
    slider("medium_details", "Medium Details", MEDIUM_DETAILS_RANGE),
    slider("large_details", "Large Details", LARGE_DETAILS_RANGE),
];
