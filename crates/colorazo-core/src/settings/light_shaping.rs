//! Light Shaping · `light_shaping` (filter 65; the user's idea, 2026-12-18): dodging and burning of broad
//! areas, like many feathered radial filters. The pixel maths and the ranges are shared with Silverazo
//! (`azo_core::filters::light_shaping`, `azo_core::settings::LIGHT_SHAPING_*`).

use super::controls::{slider, Control};
use super::Range;
use azo_core::settings::{
    LightShapingValues, LIGHT_SHAPING_EDGES_RANGE, LIGHT_SHAPING_PROTECT_RANGE,
    LIGHT_SHAPING_SIZE_RANGE, LIGHT_SHAPING_STRENGTH_RANGE,
};
use serde::{Deserialize, Serialize};

const fn copy(r: azo_core::settings::Range) -> Range {
    Range::new(r.min, r.max, r.default)
}

/// Brighten (light areas) and Darken (shadow areas), %.
pub const STRENGTH_RANGE: Range = copy(LIGHT_SHAPING_STRENGTH_RANGE);
/// Area size, % of the short side.
pub const SIZE_RANGE: Range = copy(LIGHT_SHAPING_SIZE_RANGE);
/// Follow edges, %.
pub const EDGES_RANGE: Range = copy(LIGHT_SHAPING_EDGES_RANGE);
/// Protect highlights, %.
pub const PROTECT_RANGE: Range = copy(LIGHT_SHAPING_PROTECT_RANGE);

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub brighten: f32,
    pub darken: f32,
    pub size: f32,
    pub follow_edges: f32,
    pub protect_highlights: f32,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            brighten: STRENGTH_RANGE.default,
            darken: STRENGTH_RANGE.default,
            size: SIZE_RANGE.default,
            follow_edges: EDGES_RANGE.default,
            protect_highlights: PROTECT_RANGE.default,
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        self.brighten = STRENGTH_RANGE.clamp(self.brighten);
        self.darken = STRENGTH_RANGE.clamp(self.darken);
        self.size = SIZE_RANGE.clamp(self.size);
        self.follow_edges = EDGES_RANGE.clamp(self.follow_edges);
        self.protect_highlights = PROTECT_RANGE.clamp(self.protect_highlights);
    }

    /// The shared filter's values.
    pub fn values(&self) -> LightShapingValues {
        LightShapingValues {
            brighten: self.brighten,
            darken: self.darken,
            size: self.size,
            follow_edges: self.follow_edges,
            protect_highlights: self.protect_highlights,
        }
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    slider("brighten", "Brighten Light Areas", STRENGTH_RANGE),
    slider("darken", "Darken Shadow Areas", STRENGTH_RANGE),
    slider("size", "Area Size", SIZE_RANGE),
    slider("follow_edges", "Follow Edges", EDGES_RANGE),
    slider("protect_highlights", "Protect Highlights", PROTECT_RANGE),
];
