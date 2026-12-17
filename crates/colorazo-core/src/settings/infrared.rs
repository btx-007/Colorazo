//! Infrared · `infrared` (BUILD_PLAN §6.39).

use super::controls::{slider, Control};
use super::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Method {
    #[default]
    BwIr,
    BwIrGlow,
    ColorIrClassic,
    ColorIrRedFoliage,
    ColorIrGold,
}

impl Method {
    pub const ALL: [Method; 5] = [
        Method::BwIr,
        Method::BwIrGlow,
        Method::ColorIrClassic,
        Method::ColorIrRedFoliage,
        Method::ColorIrGold,
    ];
}

pub const GLOW_RANGE: Range = PCT_RANGE;
pub const STRENGTH_RANGE: Range = pct(100.0);

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub method: Method,
    pub brightness: f32,
    pub contrast: f32,
    /// Default 40 for B&W IR Glow (set by its look), else 0.
    pub glow: f32,
    pub strength: f32,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            method: Method::BwIr,
            brightness: SIGNED_RANGE.default,
            contrast: SIGNED_RANGE.default,
            glow: GLOW_RANGE.default,
            strength: STRENGTH_RANGE.default,
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        self.brightness = SIGNED_RANGE.clamp(self.brightness);
        self.contrast = SIGNED_RANGE.clamp(self.contrast);
        self.glow = GLOW_RANGE.clamp(self.glow);
        self.strength = STRENGTH_RANGE.clamp(self.strength);
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    Control::Choice {
        key: "method",
        label: "Method",
        options: &[
            ("bw_ir", "Bw Ir"),
            ("bw_ir_glow", "Bw Ir Glow"),
            ("color_ir_classic", "Color Ir Classic"),
            ("color_ir_red_foliage", "Color Ir Red Foliage"),
            ("color_ir_gold", "Color Ir Gold"),
        ],
    },
    slider("brightness", "Brightness", SIGNED_RANGE),
    slider("contrast", "Contrast", SIGNED_RANGE),
    slider("glow", "Glow", GLOW_RANGE),
    slider("strength", "Strength", STRENGTH_RANGE),
];
