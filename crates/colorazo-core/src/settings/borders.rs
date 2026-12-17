//! Image Borders · `borders` (BUILD_PLAN §6.37): the shared border types of `azo-core`, in black or white.

use super::controls::{slider, Control};
use alloc::string::{String, ToString};
pub use azo_core::settings::{BORDER_SIZE_RANGE, BORDER_SPREAD_RANGE, BORDER_STYLE_RANGE, OFF};
use serde::{Deserialize, Serialize};

/// Border colour.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BorderColour {
    #[default]
    Black,
    White,
}

impl BorderColour {
    /// The flat value the border is drawn with.
    pub fn value(self) -> f32 {
        match self {
            BorderColour::Black => 0.0,
            BorderColour::White => 1.0,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    /// [`OFF`] or `type_1` … `type_15`.
    pub border_id: String,
    pub size: f32,
    pub spread: f32,
    pub style: f32,
    /// "Vary Style" seed.
    pub seed: u32,
    pub colour: BorderColour,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            border_id: OFF.to_string(),
            size: BORDER_SIZE_RANGE.default,
            spread: BORDER_SPREAD_RANGE.default,
            style: BORDER_STYLE_RANGE.default,
            seed: 0,
            colour: BorderColour::Black,
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        if azo_core::presets::borders::border_type(&self.border_id).is_none() {
            self.border_id = OFF.to_string();
        }
        self.size = BORDER_SIZE_RANGE.clamp(self.size);
        self.spread = BORDER_SPREAD_RANGE.clamp(self.spread);
        self.style = BORDER_STYLE_RANGE.clamp(self.style);
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    Control::Custom {
        key: "border_id",
        widget: "border_type",
    },
    slider("size", "Size", BORDER_SIZE_RANGE),
    slider("spread", "Spread", BORDER_SPREAD_RANGE),
    slider("style", "Style", BORDER_STYLE_RANGE),
    Control::Custom {
        key: "seed",
        widget: "seed",
    },
    Control::Choice {
        key: "colour",
        label: "Colour",
        options: &[("black", "Black"), ("white", "White")],
    },
];
