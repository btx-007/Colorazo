//! Center Light · `center_light` (BUILD_PLAN §6.16).

use super::controls::{slider, Control};
use super::Range;
pub use azo_core::settings::VIGNETTE_CENTER_RANGE as CENTER_RANGE;
use serde::{Deserialize, Serialize};

/// 0 = circle … 100 = rectangle.
pub const SHAPE_RANGE: Range = Range::new(0.0, 100.0, 0.0);
pub const CENTER_SIZE_RANGE: Range = Range::new(0.0, 100.0, 50.0);
pub const CENTER_BRIGHTNESS_RANGE: Range = Range::new(-100.0, 100.0, 20.0);
pub const BORDER_BRIGHTNESS_RANGE: Range = Range::new(-100.0, 100.0, -50.0);

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    /// (x, y) as fractions of width / height ("place centre" tool).
    pub center: [f32; 2],
    pub shape: f32,
    pub center_size: f32,
    pub center_brightness: f32,
    pub border_brightness: f32,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            center: [CENTER_RANGE.default; 2],
            shape: SHAPE_RANGE.default,
            center_size: CENTER_SIZE_RANGE.default,
            center_brightness: CENTER_BRIGHTNESS_RANGE.default,
            border_brightness: BORDER_BRIGHTNESS_RANGE.default,
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        self.center = self.center.map(|v| CENTER_RANGE.clamp(v));
        self.shape = SHAPE_RANGE.clamp(self.shape);
        self.center_size = CENTER_SIZE_RANGE.clamp(self.center_size);
        self.center_brightness = CENTER_BRIGHTNESS_RANGE.clamp(self.center_brightness);
        self.border_brightness = BORDER_BRIGHTNESS_RANGE.clamp(self.border_brightness);
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    Control::Point {
        key: "center",
        label: "Center",
    },
    slider("shape", "Shape", SHAPE_RANGE),
    slider("center_size", "Center Size", CENTER_SIZE_RANGE),
    slider(
        "center_brightness",
        "Center Brightness",
        CENTER_BRIGHTNESS_RANGE,
    ),
    slider(
        "border_brightness",
        "Border Brightness",
        BORDER_BRIGHTNESS_RANGE,
    ),
];
