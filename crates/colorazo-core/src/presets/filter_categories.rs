//! Filter categories of the left panel's Filters list (BUILD_PLAN §8.2): Basic, Color, Contrast, Creative,
//! Detail, Film, Light, Portrait, Tone. A filter may be in several.
//!
//! The plan names the categories but does not assign the filters; this table is Colorazo's assignment
//! (recorded in `docs/tuning.md`).

use crate::registry::FilterKind;

/// One filter category.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FilterCategory {
    Basic,
    Color,
    Contrast,
    Creative,
    Detail,
    Film,
    Light,
    Portrait,
    Tone,
}

impl FilterCategory {
    /// Menu order.
    pub const ALL: [FilterCategory; 9] = [
        Self::Basic,
        Self::Color,
        Self::Contrast,
        Self::Creative,
        Self::Detail,
        Self::Film,
        Self::Light,
        Self::Portrait,
        Self::Tone,
    ];

    /// Stable id (preferences, translation keys `fcat.<id>`).
    pub fn id(self) -> &'static str {
        match self {
            Self::Basic => "basic",
            Self::Color => "color",
            Self::Contrast => "contrast",
            Self::Creative => "creative",
            Self::Detail => "detail",
            Self::Film => "film",
            Self::Light => "light",
            Self::Portrait => "portrait",
            Self::Tone => "tone",
        }
    }

    /// English name.
    pub fn name(self) -> &'static str {
        match self {
            Self::Basic => "Basic",
            Self::Color => "Color",
            Self::Contrast => "Contrast",
            Self::Creative => "Creative",
            Self::Detail => "Detail",
            Self::Film => "Film",
            Self::Light => "Light",
            Self::Portrait => "Portrait",
            Self::Tone => "Tone",
        }
    }
}

/// The categories of a filter, by its id.
pub fn categories_of(kind: FilterKind) -> &'static [FilterCategory] {
    use FilterCategory::*;
    match kind.id() {
        "global" | "white_balance" | "levels_curves" | "curves" | "vibrance_warmth"
        | "remove_cast" => &[Basic, Color],
        "pure_contrast" | "smart_contrast" => &[Basic, Contrast],
        "haze" => &[Basic, Detail],
        "white_cleaner" => &[Basic, Color],
        "hsl" | "color_grading" | "color_contrast" | "colorize" | "color_overlay"
        | "light_balance" | "skylight" | "foliage" | "autumn" | "polarizer" => &[Color],
        "bicolor" | "bicolor_custom" | "grad_color" | "grad_custom" => &[Color, Creative],
        "deep_contrast" | "texture_contrast" => &[Contrast, Detail],
        "selective_tones" | "high_key" | "low_key" => &[Contrast, Tone],
        "detail_boost" => &[Detail],
        "bw" | "duotone" | "paper_toner" | "paper_ink" | "style_toner" => &[Tone, Creative],
        "solarize" | "infrared" | "cross_process" | "bleach_bypass" => &[Creative, Film],
        "film_faded" | "film_modern" | "film_toy" | "film_early" | "film_grain"
        | "grain_profiles" | "old_photo" | "instant_transfer" | "halation" => &[Film],
        "dodge_burn" => &[Contrast, Detail, Tone],
        "light_shaping" => &[Light, Tone],
        "auto_enhance" => &[Basic, Color, Light],
        "borders" => &[Film, Creative],
        "night" | "muted_morning" | "pastel" => &[Creative, Light],
        "sunlight" | "center_light" | "reflector" | "fog" | "grad_fog" | "grad_nd" => &[Light],
        "vignette" | "lens_vignette" | "blur_vignette" => &[Light, Creative],
        "skin" | "portrait_glow" | "soft_focus" => &[Portrait],
        _ => &[],
    }
}

/// True if `kind` is in category `c`.
pub fn in_category(kind: FilterKind, c: FilterCategory) -> bool {
    categories_of(kind).contains(&c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_filter_has_a_category_and_every_category_has_filters() {
        for k in FilterKind::ALL {
            assert!(!categories_of(*k).is_empty(), "{} has no category", k.id());
        }
        for c in FilterCategory::ALL {
            let n = FilterKind::ALL
                .iter()
                .filter(|k| in_category(**k, c))
                .count();
            assert!(n >= 3, "{} has only {n} filters", c.name());
        }
    }
}
