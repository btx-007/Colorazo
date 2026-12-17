//! Black & White · `bw` (BUILD_PLAN §6.1).

use super::controls::{hue, slider, Control};
use super::{Range, SIGNED_RANGE};
use serde::{Deserialize, Serialize};

/// Colour-filter hue, degrees.
pub const FILTER_HUE_RANGE: Range = Range::new(0.0, 360.0, 30.0);
/// Colour-filter strength, %.
pub const FILTER_STRENGTH_RANGE: Range = Range::new(0.0, 100.0, 0.0);
/// Dynamic Contrast amount, %.
pub const DYNAMIC_RANGE: Range = Range::new(0.0, 100.0, 40.0);

/// Which extra controls the filter shows (p.274).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    #[default]
    Conversion,
    TonalEnhancer,
    DynamicContrast,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub mode: Mode,
    pub filter_hue: f32,
    pub filter_strength: f32,
    pub brightness: f32,
    pub contrast: f32,
    /// Tonal Enhancer only.
    pub highlights: f32,
    pub midtones: f32,
    pub shadows: f32,
    /// Dynamic Contrast only.
    pub dynamic: f32,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            mode: Mode::Conversion,
            filter_hue: FILTER_HUE_RANGE.default,
            filter_strength: FILTER_STRENGTH_RANGE.default,
            brightness: SIGNED_RANGE.default,
            contrast: SIGNED_RANGE.default,
            highlights: SIGNED_RANGE.default,
            midtones: SIGNED_RANGE.default,
            shadows: SIGNED_RANGE.default,
            dynamic: DYNAMIC_RANGE.default,
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        self.filter_hue = FILTER_HUE_RANGE.clamp(self.filter_hue);
        self.filter_strength = FILTER_STRENGTH_RANGE.clamp(self.filter_strength);
        for v in [
            &mut self.brightness,
            &mut self.contrast,
            &mut self.highlights,
            &mut self.midtones,
            &mut self.shadows,
        ] {
            *v = SIGNED_RANGE.clamp(*v);
        }
        self.dynamic = DYNAMIC_RANGE.clamp(self.dynamic);
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    Control::Choice {
        key: "mode",
        label: "Mode",
        options: &[
            ("conversion", "Conversion"),
            ("tonal_enhancer", "Tonal Enhancer"),
            ("dynamic_contrast", "Dynamic Contrast"),
        ],
    },
    hue("filter_hue", "Filter Hue", FILTER_HUE_RANGE),
    slider("filter_strength", "Filter Strength", FILTER_STRENGTH_RANGE),
    slider("brightness", "Brightness", SIGNED_RANGE),
    slider("contrast", "Contrast", SIGNED_RANGE),
    slider("highlights", "Highlights", SIGNED_RANGE),
    slider("midtones", "Midtones", SIGNED_RANGE),
    slider("shadows", "Shadows", SIGNED_RANGE),
    slider("dynamic", "Dynamic", DYNAMIC_RANGE),
];
