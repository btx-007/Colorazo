//! HSL · `hsl` (BUILD_PLAN §6.35): eight colour channels plus a global channel.

use super::controls::{slider, Control};
use super::{HUE_ROTATE_RANGE, PICKER_RADIUS_RANGE, SIGNED_RANGE};
use azo_core::settings::HUE_TRAP_RANGE;
use serde::{Deserialize, Serialize};

/// The colour channels, in tile order: name and centre hue (degrees on the RGB colour wheel).
pub const CHANNELS: [(&str, f32); 8] = [
    ("Red", 0.0),
    ("Orange", 30.0),
    ("Yellow", 60.0),
    ("Green", 120.0),
    ("Cyan", 180.0),
    ("Blue", 240.0),
    ("Purple", 270.0),
    ("Magenta", 300.0),
];
/// Default hue range: flat ±15° around the centre, falling off to 0 at ±30°.
pub const FLAT_HALF: f32 = 15.0;
pub const FALLOFF_HALF: f32 = 30.0;
/// A channel's Hue slider at ±100 turns hues by this many degrees.
pub const HUE_SHIFT_DEG: f32 = 30.0;

/// One colour channel.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Channel {
    /// −100..100 (= ±30°).
    pub hue: f32,
    pub saturation: f32,
    pub luminance: f32,
    /// > 0 pulls the hues of this range toward its centre, < 0 pushes them apart.
    pub uniformity: f32,
    /// Hue trapezoid `[a, b, c, d]` in degrees: 0 below a, rising to 1 at b, flat to c, 0 at d.
    pub range: [f32; 4],
}

impl Channel {
    /// A neutral channel centred on `centre` degrees.
    pub fn centred(centre: f32) -> Self {
        Self {
            hue: 0.0,
            saturation: 0.0,
            luminance: 0.0,
            uniformity: 0.0,
            range: [
                centre - FALLOFF_HALF,
                centre - FLAT_HALF,
                centre + FLAT_HALF,
                centre + FALLOFF_HALF,
            ],
        }
    }
    /// True when the sliders change nothing (the range alone does nothing).
    pub fn is_neutral(&self) -> bool {
        self.hue == 0.0 && self.saturation == 0.0 && self.luminance == 0.0 && self.uniformity == 0.0
    }
    /// Centre of the flat part of the range.
    pub fn centre(&self) -> f32 {
        (self.range[1] + self.range[2]) / 2.0
    }
}

impl Default for Channel {
    fn default() -> Self {
        Self::centred(0.0)
    }
}

/// The Global channel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Global {
    /// Degrees, [`HUE_ROTATE_RANGE`].
    pub hue: f32,
    pub saturation: f32,
    pub vibrancy: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub global: Global,
    /// In the order of [`CHANNELS`].
    pub channels: [Channel; 8],
    pub picker_radius: f32,
    /// UI: the selected tile, `None` = Global.
    pub selected: Option<u8>,
    /// UI: the range handles move in pairs (chain button).
    pub chain: bool,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            global: Global::default(),
            channels: CHANNELS.map(|(_, c)| Channel::centred(c)),
            picker_radius: PICKER_RADIUS_RANGE.default,
            selected: None,
            chain: true,
        }
    }
}

impl Params {
    pub fn clamp(&mut self) {
        let g = &mut self.global;
        g.hue = HUE_ROTATE_RANGE.clamp(g.hue);
        g.saturation = SIGNED_RANGE.clamp(g.saturation);
        g.vibrancy = SIGNED_RANGE.clamp(g.vibrancy);
        for c in &mut self.channels {
            for v in [
                &mut c.hue,
                &mut c.saturation,
                &mut c.luminance,
                &mut c.uniformity,
            ] {
                *v = SIGNED_RANGE.clamp(*v);
            }
            for v in &mut c.range {
                *v = HUE_TRAP_RANGE.clamp(*v);
            }
            c.range.sort_by(|a, b| a.total_cmp(b));
        }
        self.picker_radius = PICKER_RADIUS_RANGE.clamp(self.picker_radius);
        if self.selected.is_some_and(|i| i as usize >= CHANNELS.len()) {
            self.selected = None;
        }
    }

    /// True when nothing changes the image (UI fields and ranges do not count).
    pub fn is_identity(&self) -> bool {
        self.global == Global::default() && self.channels.iter().all(Channel::is_neutral)
    }
}

/// What the GUI shows, top to bottom (`settings::controls`).
pub const CONTROLS: &[Control] = &[
    Control::Custom {
        key: "global",
        widget: "hsl",
    },
    Control::Custom {
        key: "channels",
        widget: "hsl",
    },
    slider("picker_radius", "Picker Radius", PICKER_RADIUS_RANGE),
    Control::Custom {
        key: "selected",
        widget: "hsl",
    },
    Control::Switch {
        key: "chain",
        label: "Chain",
    },
];
