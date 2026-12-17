//! Color Grading · `color_grading` (BUILD_PLAN §6.8).

use super::controls::{slider, Control};
use super::*;
use serde::{Deserialize, Serialize};

/// Hue of a range's colour, degrees.
pub const HUE_RANGE: Range = hue_range(0.0);
/// Saturation of a range's colour, % (0 = picker at the wheel centre: no colour).
pub const SATURATION_RANGE: Range = PCT_RANGE;
/// Lightness change of a range, %.
pub const LUMINANCE_RANGE: Range = SIGNED_RANGE;
/// Shadows (−) ↔ highlights (+) balance, %.
pub const BALANCE_RANGE: Range = SIGNED_RANGE;

/// One colour range of the wheel (global, shadows, midtones or highlights).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Grade {
    pub hue: f32,
    pub saturation: f32,
    pub luminance: f32,
}

impl Grade {
    /// `Grade { hue, saturation, luminance: 0 }`.
    pub const fn hs(hue: f32, saturation: f32) -> Self {
        Self {
            hue,
            saturation,
            luminance: 0.0,
        }
    }

    pub fn clamp(&mut self) {
        self.hue = HUE_RANGE.clamp(self.hue);
        self.saturation = SATURATION_RANGE.clamp(self.saturation);
        self.luminance = LUMINANCE_RANGE.clamp(self.luminance);
    }

    /// True when the range changes nothing.
    pub fn is_neutral(&self) -> bool {
        self.saturation == 0.0 && self.luminance == 0.0
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub global: Grade,
    pub shadows: Grade,
    pub midtones: Grade,
    pub highlights: Grade,
    pub balance: f32,
}

impl Params {
    pub fn clamp(&mut self) {
        for g in [
            &mut self.global,
            &mut self.shadows,
            &mut self.midtones,
            &mut self.highlights,
        ] {
            g.clamp();
        }
        self.balance = BALANCE_RANGE.clamp(self.balance);
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    Control::Custom {
        key: "global",
        widget: "grade",
    },
    Control::Custom {
        key: "shadows",
        widget: "grade",
    },
    Control::Custom {
        key: "midtones",
        widget: "grade",
    },
    Control::Custom {
        key: "highlights",
        widget: "grade",
    },
    slider("balance", "Balance", BALANCE_RANGE),
];
