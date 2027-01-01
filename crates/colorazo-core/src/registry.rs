//! The filter registry: every filter's kind, description, parameters and `apply`, in one table.
//!
//! **Adding a filter** (BUILD_PLAN §6.0): write `settings/<id>.rs` (its `Params` with ranges and
//! `clamp`) and `filters/<id>.rs` (`INFO`, `look`, `apply`, `measure`, `reach_pct`, tests), declare both
//! modules, then add one line `Variant => <id>` to the [`registry!`] call at the bottom of this file.

use crate::filters::FilterCtx;
use crate::space::ImageE;
use crate::stats::Stats;
use alloc::string::String;

/// What the app needs to know about a filter (BUILD_PLAN §6.0).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FilterInfo {
    /// Stable id, used in settings and preset files.
    pub id: &'static str,
    /// English name (the UI shows the translation of `name_key`).
    pub name: &'static str,
    pub name_key: &'static str,
    /// Page of the reference guide the filter follows (for the docs).
    pub page: u16,
    /// False for filters without a blend menu (always Normal, §5.2).
    pub blend_allowed: bool,
    /// Usable in the WASM plug-in (no whole-image measurements, no big blurs).
    pub plugin_safe: bool,
    /// Cannot work without whole-image statistics (measured on the proxy, §5.1).
    pub needs_stats: bool,
    /// Names of the looks in the look menu; look 01 (`looks[0]`) is the factory default.
    pub looks: &'static [&'static str],
}

macro_rules! registry {
    ($($variant:ident => $m:ident),* $(,)?) => {
        /// Which filter. Stored in settings files as its `INFO.id`.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub enum FilterKind {
            $($variant),*
        }

        /// The parameters of one filter instance.
        #[derive(Clone, Debug, PartialEq)]
        pub enum FilterParams {
            $($variant(crate::settings::$m::Params)),*
        }

        impl FilterKind {
            /// Every filter, in registry order.
            pub const ALL: &'static [FilterKind] = &[$(FilterKind::$variant),*];

            pub fn info(self) -> &'static FilterInfo {
                match self {
                    $(FilterKind::$variant => &crate::filters::$m::INFO),*
                }
            }

            /// Neutral parameters (`Params::default()`).
            pub fn default_params(self) -> FilterParams {
                match self {
                    $(FilterKind::$variant => FilterParams::$variant(Default::default())),*
                }
            }

            /// The parameters of look `n` (0-based: look 01 is `n = 0`), `None` past the end.
            pub fn look(self, n: usize) -> Option<FilterParams> {
                match self {
                    $(FilterKind::$variant => crate::filters::$m::look(n).map(FilterParams::$variant)),*
                }
            }

            /// What the GUI shows for this filter (`settings::controls`).
            pub fn controls(self) -> &'static [crate::settings::controls::Control] {
                match self {
                    $(FilterKind::$variant => crate::settings::$m::CONTROLS),*
                }
            }

            /// Parameters from JSON (missing keys take their defaults; the result is clamped).
            pub fn parse_params(self, v: serde_json::Value) -> Result<FilterParams, serde_json::Error> {
                let mut p = match self {
                    $(FilterKind::$variant => FilterParams::$variant(serde_json::from_value(v)?)),*
                };
                p.clamp();
                Ok(p)
            }
        }

        impl FilterParams {
            pub fn kind(&self) -> FilterKind {
                match self {
                    $(FilterParams::$variant(_) => FilterKind::$variant),*
                }
            }

            /// Clamps every value into its range (NaN → default, unknown ids → off).
            pub fn clamp(&mut self) {
                match self {
                    $(FilterParams::$variant(p) => p.clamp()),*
                }
            }

            pub fn to_value(&self) -> serde_json::Value {
                match self {
                    $(FilterParams::$variant(p) => serde_json::to_value(p).unwrap_or_default()),*
                }
            }

            /// Runs the filter. The result is in range (every filter ends with `fit`).
            pub fn apply(&self, img: &ImageE, ctx: &FilterCtx, stats: Option<&Stats>) -> ImageE {
                match self {
                    $(FilterParams::$variant(p) => crate::filters::$m::apply(img, p, ctx, stats)),*
                }
            }

            /// Whole-image numbers this filter wants measured on the proxy (`None` = nothing).
            pub fn measure(&self, img: &ImageE, ctx: &FilterCtx) -> Option<Stats> {
                match self {
                    $(FilterParams::$variant(p) => crate::filters::$m::measure(img, p, ctx)),*
                }
            }

            /// How far the filter's blurs reach, in % of the short side (for tile margins).
            pub fn reach_pct(&self) -> f32 {
                match self {
                    $(FilterParams::$variant(p) => crate::filters::$m::reach_pct(p)),*
                }
            }
        }
    };
}

impl FilterKind {
    /// The kind with this id (`INFO.id`), case-insensitive.
    pub fn from_id(id: &str) -> Option<FilterKind> {
        FilterKind::ALL
            .iter()
            .copied()
            .find(|k| k.info().id.eq_ignore_ascii_case(id))
    }

    pub fn id(self) -> &'static str {
        self.info().id
    }

    /// Look number `n` (0-based) by its menu name or number: "02", "2", "Gentle S" or "gentle_s".
    pub fn look_index(self, name: &str) -> Option<usize> {
        let looks = self.info().looks;
        if let Ok(n) = name.trim().parse::<usize>() {
            return (n >= 1 && n <= looks.len()).then(|| n - 1);
        }
        let norm = |s: &str| -> String {
            s.trim()
                .chars()
                .map(|c| {
                    if c == ' ' || c == '-' {
                        '_'
                    } else {
                        c.to_ascii_lowercase()
                    }
                })
                .collect()
        };
        let want = norm(name);
        looks.iter().position(|l| norm(l) == want)
    }
}

registry! {
    Curves => curves,
    SelectiveTones => selective_tones,
    Haze => haze,
    FilmGrain => film_grain,
    GrainProfiles => grain_profiles,
    Borders => borders,
    Vignette => vignette,
    Global => global,
    WhiteBalance => white_balance,
    Hsl => hsl,
    // Phase 2: tone, contrast, detail.
    Bw => bw,
    PureContrast => pure_contrast,
    DeepContrast => deep_contrast,
    DetailBoost => detail_boost,
    TextureContrast => texture_contrast,
    SmartContrast => smart_contrast,
    HighKey => high_key,
    LowKey => low_key,
    CenterLight => center_light,
    Solarize => solarize,
    BleachBypass => bleach_bypass,
    // Phase 3: colour.
    ColorGrading => color_grading,
    Colorize => colorize,
    ColorOverlay => color_overlay,
    ColorContrast => color_contrast,
    VibranceWarmth => vibrance_warmth,
    Bicolor => bicolor,
    BicolorCustom => bicolor_custom,
    GradColor => grad_color,
    GradFog => grad_fog,
    GradNd => grad_nd,
    GradCustom => grad_custom,
    LightBalance => light_balance,
    Skylight => skylight,
    Sunlight => sunlight,
    Polarizer => polarizer,
    RemoveCast => remove_cast,
    WhiteCleaner => white_cleaner,
    Foliage => foliage,
    Autumn => autumn,
    CrossProcess => cross_process,
    Duotone => duotone,
    PaperToner => paper_toner,
    PaperInk => paper_ink,
    StyleToner => style_toner,
    Infrared => infrared,
    // Phase 4 filter built early: Graduated Fog uses it.
    Fog => fog,
    // Phase 4: light, softness, film.
    SoftFocus => soft_focus,
    PortraitGlow => portrait_glow,
    Skin => skin,
    Halation => halation,
    Pastel => pastel,
    Night => night,
    MutedMorning => muted_morning,
    Reflector => reflector,
    BlurVignette => blur_vignette,
    LensVignette => lens_vignette,
    FilmFaded => film_faded,
    FilmModern => film_modern,
    FilmToy => film_toy,
    FilmEarly => film_early,
    OldPhoto => old_photo,
    InstantTransfer => instant_transfer,
    // After phase 10: shared with Silverazo.
    DodgeBurn => dodge_burn,
    LightShaping => light_shaping,
    AutoEnhance => auto_enhance,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The GUI's control lists cover every setting, name only real settings, and their slider ranges are the
    /// ranges `clamp` enforces (AGENTS.md rule 5).
    #[test]
    fn controls_match_the_settings() {
        use crate::settings::controls::Control;
        for &k in FilterKind::ALL {
            let v = k.default_params().to_value();
            let obj = v.as_object().expect("params are a JSON object");
            let controls = k.controls();
            let keys: alloc::vec::Vec<&str> = controls.iter().flat_map(|c| c.keys()).collect();
            for key in obj.keys() {
                assert!(
                    keys.contains(&key.as_str()),
                    "{k:?}: no control for `{key}`"
                );
            }
            for key in &keys {
                assert!(obj.contains_key(*key), "{k:?}: control for unknown `{key}`");
            }
            let mut sliders = alloc::vec::Vec::new();
            for c in controls {
                match c {
                    Control::Advanced(cs) => sliders.extend(cs.iter()),
                    c => sliders.push(c),
                }
            }
            for c in sliders {
                if let Control::Choice { key, options, .. } = c {
                    for (value, _) in *options {
                        let mut o = obj.clone();
                        o.insert((*key).into(), serde_json::json!(value));
                        let p = k
                            .parse_params(serde_json::Value::Object(o))
                            .unwrap_or_else(|e| panic!("{k:?}.{key} = {value}: {e}"));
                        assert_eq!(p.to_value()[*key], serde_json::json!(value), "{k:?}.{key}");
                    }
                }
                if let Control::Slider { key, range, .. } = c {
                    for end in [range.min, range.max] {
                        let mut o = obj.clone();
                        o.insert((*key).into(), serde_json::json!(end));
                        let p = k.parse_params(serde_json::Value::Object(o)).unwrap();
                        let got = p.to_value()[*key].as_f64().unwrap() as f32;
                        assert_eq!(got, end, "{k:?}.{key}: range end {end} is clamped to {got}");
                    }
                }
            }
        }
    }

    #[test]
    fn ids_are_unique_and_round_trip() {
        for (i, k) in FilterKind::ALL.iter().enumerate() {
            assert_eq!(FilterKind::from_id(k.id()), Some(*k));
            for other in &FilterKind::ALL[i + 1..] {
                assert_ne!(k.id(), other.id());
            }
            assert_eq!(k.default_params().kind(), *k);
        }
        assert_eq!(FilterKind::from_id("no_such_filter"), None);
    }

    /// Every look exists, has the right kind, and is already clamped (BUILD_PLAN §6.0).
    #[test]
    fn looks_load_and_clamp() {
        for &k in FilterKind::ALL {
            let n = k.info().looks.len();
            assert!(n >= 1, "{k:?} has no look");
            for i in 0..n {
                let p = k.look(i).unwrap_or_else(|| panic!("{k:?} look {i}"));
                assert_eq!(p.kind(), k);
                let mut c = p.clone();
                c.clamp();
                assert_eq!(c, p, "{k:?} look {i} is out of range");
                // JSON round trip.
                assert_eq!(k.parse_params(p.to_value()).unwrap(), p);
            }
            assert!(k.look(n).is_none());
        }
    }

    #[test]
    fn look_names_resolve() {
        assert_eq!(FilterKind::Curves.look_index("02"), Some(1));
        assert_eq!(FilterKind::Curves.look_index("gentle_s"), Some(1));
        assert_eq!(FilterKind::Curves.look_index("Gentle S"), Some(1));
        assert_eq!(FilterKind::Curves.look_index("99"), None);
        assert_eq!(FilterKind::Vignette.look_index("lens_darken_soft"), Some(0));
    }
}
