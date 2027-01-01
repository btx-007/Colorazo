//! The `Params` struct of every filter: its sliders, their ranges and defaults (the **one** place for them,
//! AGENTS.md rule 5). `Params::default()` is the neutral setting where the filter has one; look 01 (the
//! values a newly added filter gets) is in the filter module (`filters/<id>.rs`).
//!
//! Every struct has `#[serde(default)]`: missing keys take their defaults and unknown keys are ignored.

pub use azo_core::settings::Range;
pub mod controls;

pub mod auto_enhance;
pub mod autumn;
pub mod bicolor;
pub mod bicolor_custom;
pub mod bleach_bypass;
pub mod blur_vignette;
pub mod borders;
pub mod bw;
pub mod center_light;
pub mod color_contrast;
pub mod color_grading;
pub mod color_overlay;
pub mod colorize;
pub mod cross_process;
pub mod curves;
pub mod deep_contrast;
pub mod detail_boost;
pub mod dodge_burn;
pub mod duotone;
pub mod film_early;
pub mod film_faded;
pub mod film_grain;
pub mod film_look;
pub mod film_modern;
pub mod film_toy;
pub mod fog;
pub mod foliage;
pub mod global;
pub mod grad_color;
pub mod grad_custom;
pub mod grad_fog;
pub mod grad_nd;
pub mod grain_profiles;
pub mod halation;
pub mod haze;
pub mod high_key;
pub mod hsl;
pub mod infrared;
pub mod instant_transfer;
pub mod lens_vignette;
pub mod light_balance;
pub mod light_shaping;
pub mod low_key;
pub mod muted_morning;
pub mod night;
pub mod old_photo;
pub mod paper_ink;
pub mod paper_toner;
pub mod pastel;
pub mod polarizer;
pub mod portrait_glow;
pub mod pure_contrast;
pub mod reflector;
pub mod remove_cast;
pub mod selective_tones;
pub mod skin;
pub mod skylight;
pub mod smart_contrast;
pub mod soft_focus;
pub mod solarize;
pub mod style_toner;
pub mod sunlight;
pub mod texture_contrast;
pub mod vibrance_warmth;
pub mod vignette;
pub mod white_balance;
pub mod white_cleaner;

/// −100..100 %, default 0: most colour and tone sliders.
pub const SIGNED_RANGE: Range = Range::new(-100.0, 100.0, 0.0);
/// Hue rotation in degrees.
pub const HUE_ROTATE_RANGE: Range = Range::new(-180.0, 180.0, 0.0);
/// Transition width of the graduated and two-colour filters, %.
pub const BLEND_RANGE: Range = Range::new(0.0, 100.0, 50.0);
/// Rotation of a gradient, degrees.
pub const ROTATION_RANGE: Range = Range::new(-180.0, 180.0, 0.0);
/// 0..100 %.
pub const PCT_RANGE: Range = Range::new(0.0, 100.0, 0.0);

/// A hue slider 0..360° with the given default.
pub const fn hue_range(default: f32) -> Range {
    Range::new(0.0, 360.0, default)
}
/// A 0..100 % slider with the given default.
pub const fn pct(default: f32) -> Range {
    Range::new(0.0, 100.0, default)
}
/// A −100..100 % slider with the given default.
pub const fn signed(default: f32) -> Range {
    Range::new(-100.0, 100.0, default)
}

/// The gradient of the graduated and two-colour filters (BUILD_PLAN §6.0): transition, position, angle.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct GradientParams {
    /// Transition width, %.
    pub blend: f32,
    /// Moves the line down (+) or up (−), %.
    pub shift: f32,
    /// Angle of the line, degrees (0 = horizontal).
    pub rotation: f32,
}

impl Default for GradientParams {
    fn default() -> Self {
        Self {
            blend: BLEND_RANGE.default,
            shift: SIGNED_RANGE.default,
            rotation: ROTATION_RANGE.default,
        }
    }
}

impl GradientParams {
    pub fn clamp(&mut self) {
        self.blend = BLEND_RANGE.clamp(self.blend);
        self.shift = SIGNED_RANGE.clamp(self.shift);
        self.rotation = ROTATION_RANGE.clamp(self.rotation);
    }

    /// The gradient for a canvas.
    pub fn gradient(&self, canvas: &azo_core::filters::Canvas) -> crate::filters::shapes::Gradient {
        crate::filters::shapes::Gradient::new(
            canvas,
            self.shift / 100.0,
            self.rotation,
            self.blend / 100.0,
        )
    }
}

/// Radius of the colour picker, pixels on screen.
pub const PICKER_RADIUS_RANGE: Range = Range::new(1.0, 50.0, 5.0);
