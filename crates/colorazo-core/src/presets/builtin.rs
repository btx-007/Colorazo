//! The 40 built-in presets (BUILD_PLAN §8.1), compiled in from the plan's table.
//!
//! Recipe notation, stacked left to right with ` + `: `filter(look)` (look number "02" or look name) or
//! `filter{param: value, …}` (look 01 with these values changed); a trailing `@Mode:mix` sets the blend
//! mode and mix. A preset that uses a filter this version does not have yet cannot be built
//! ([`PresetError::MissingFilter`]): the filters arrive phase by phase.

use crate::blend::BlendMode;
use crate::registry::FilterKind;
use crate::stack::Settings;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// One built-in preset.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BuiltinPreset {
    pub number: u16,
    pub name: &'static str,
    pub categories: &'static [&'static str],
    pub recipe: &'static str,
}

impl BuiltinPreset {
    /// "014 Teal & Orange".
    pub fn label(&self) -> String {
        alloc::format!("{:03} {}", self.number, self.name)
    }

    /// The stack this preset describes.
    pub fn build(&self) -> Result<Settings, PresetError> {
        parse_recipe(self.recipe)
    }
}

/// Why a recipe cannot be built.
#[derive(Clone, Debug, PartialEq)]
pub enum PresetError {
    /// The filter is not part of this version yet.
    MissingFilter(String),
    /// The recipe text is malformed (a bug in the table).
    Syntax(String),
}

impl core::fmt::Display for PresetError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            PresetError::MissingFilter(id) => write!(f, "the filter \"{id}\" is not built yet"),
            PresetError::Syntax(s) => write!(f, "bad recipe: {s}"),
        }
    }
}

const fn p(
    number: u16,
    name: &'static str,
    categories: &'static [&'static str],
    recipe: &'static str,
) -> BuiltinPreset {
    BuiltinPreset {
        number,
        name,
        categories,
        recipe,
    }
}

const BASIC: &str = "Basic Adjustments";
const ARCH: &str = "Architecture";
const COLOR: &str = "Color";
const CONTRAST: &str = "Contrast";
const CREATIVE: &str = "Creative";
const LANDSCAPE: &str = "Landscape";
const PORTRAIT: &str = "Portrait";
const VINTAGE: &str = "Vintage";
const BW: &str = "Black & White";

/// Every category, in menu order.
pub const CATEGORIES: [&str; 9] = [
    BASIC, ARCH, COLOR, CONTRAST, CREATIVE, LANDSCAPE, PORTRAIT, VINTAGE, BW,
];

pub const PRESETS: &[BuiltinPreset] = &[
    p(0, "Neutral", &[], ""),
    p(
        1,
        "Clean Pop",
        &[BASIC, COLOR],
        "smart_contrast(01) + vibrance_warmth(01)",
    ),
    p(
        2,
        "Natural Boost",
        &[BASIC, LANDSCAPE],
        "global(02) + detail_boost{detail: 25}",
    ),
    p(
        3,
        "Bright & Airy",
        &[BASIC, PORTRAIT],
        "high_key{brightness: 30} + pastel(03)",
    ),
    p(
        4,
        "Gentle Contrast",
        &[BASIC, CONTRAST],
        "pure_contrast(02) + selective_tones(02)",
    ),
    p(
        5,
        "True Color",
        &[BASIC, COLOR],
        "remove_cast(01) + white_cleaner(01)",
    ),
    p(
        6,
        "Warm Day",
        &[BASIC, COLOR],
        "white_balance{temperature: 25} + sunlight(01)",
    ),
    p(
        7,
        "Cool Day",
        &[BASIC, COLOR],
        "light_balance(02) + global{saturation: 10}",
    ),
    p(
        8,
        "Clear Air",
        &[BASIC, LANDSCAPE],
        "haze(01) + vibrance_warmth(01)",
    ),
    p(
        9,
        "City Lines",
        &[ARCH, CONTRAST],
        "detail_boost(02) + pure_contrast(01) + grad_nd(01)",
    ),
    p(
        10,
        "Concrete",
        &[ARCH],
        "bleach_bypass(02) + texture_contrast(Fine)",
    ),
    p(
        11,
        "Glass & Steel",
        &[ARCH, COLOR],
        "color_grading(03) + texture_contrast(Standard)",
    ),
    p(
        12,
        "Night Facade",
        &[ARCH, CREATIVE],
        "night(Blue) + halation(02) @Screen:60",
    ),
    p(
        13,
        "Old Town",
        &[ARCH, VINTAGE],
        "film_early(Early 3 Warm Print) + vignette(lens_darken_soft)",
    ),
    p(
        14,
        "Teal & Orange",
        &[COLOR, CREATIVE],
        "color_grading(03) + global{contrast: 15}",
    ),
    p(
        15,
        "Golden Hour",
        &[COLOR, LANDSCAPE],
        "sunlight(02) + grad_color(Tobacco)",
    ),
    p(
        16,
        "Forest Light",
        &[COLOR, LANDSCAPE],
        "foliage(01) + color_grading(02)",
    ),
    p(
        17,
        "Autumn Road",
        &[COLOR, LANDSCAPE],
        "autumn(02) + detail_boost{detail: 30}",
    ),
    p(
        18,
        "Deep Sky",
        &[LANDSCAPE, CONTRAST],
        "polarizer(02) + grad_nd(02)",
    ),
    p(
        19,
        "Misty Valley",
        &[LANDSCAPE, CREATIVE],
        "grad_fog(01) + color_grading(05)",
    ),
    p(
        20,
        "Big Drama",
        &[CONTRAST, CREATIVE],
        "deep_contrast(02) + texture_contrast(Strong) + lens_vignette(02)",
    ),
    p(
        21,
        "Hard Light",
        &[CONTRAST],
        "pure_contrast(03) + bleach_bypass(01) @Overlay:50",
    ),
    p(
        22,
        "Fine Detail",
        &[CONTRAST],
        "detail_boost(02) + selective_tones(03)",
    ),
    p(
        23,
        "Soft Portrait",
        &[PORTRAIT],
        "skin(01) + portrait_glow(01) + vibrance_warmth(03)",
    ),
    p(
        24,
        "Glow Portrait",
        &[PORTRAIT, CREATIVE],
        "portrait_glow(03) + soft_focus(01) @Multiply:20",
    ),
    p(
        25,
        "Studio Clean",
        &[PORTRAIT, BASIC],
        "white_cleaner(01) + skin(03) + pure_contrast(02)",
    ),
    p(
        26,
        "Window Light",
        &[PORTRAIT],
        "reflector(Soft Gold) + center_light(01)",
    ),
    p(
        27,
        "Low-Key Portrait",
        &[PORTRAIT, CONTRAST],
        "low_key(03) + center_light(01)",
    ),
    p(
        28,
        "Faded Summer",
        &[VINTAGE, CREATIVE],
        "film_faded(Faded 2 Warm) + halation(01)",
    ),
    p(29, "Toy Camera", &[VINTAGE, CREATIVE], "film_toy(Toy 1)"),
    p(
        30,
        "Seventies",
        &[VINTAGE],
        "film_early(Early 6 Faded Album) + film_grain(02)",
    ),
    p(31, "Instant Memory", &[VINTAGE], "instant_transfer(01)"),
    p(
        32,
        "Cross Street",
        &[VINTAGE, CREATIVE],
        "cross_process(N1) + lens_vignette(01)",
    ),
    p(33, "Old Album", &[VINTAGE, BW], "old_photo(Sepia Print)"),
    p(
        34,
        "Infrared Dream",
        &[CREATIVE, LANDSCAPE],
        "infrared(Color IR Classic) + portrait_glow(01) @Screen:40",
    ),
    p(
        35,
        "Duotone Blue",
        &[CREATIVE, BW],
        "duotone(02) + texture_contrast(Soft)",
    ),
    p(
        36,
        "Silver Classic",
        &[BW],
        "bw(02) + texture_contrast(Standard) + vignette(lens_darken_soft)",
    ),
    p(37, "Selenium", &[BW], "bw(01) + paper_toner(Selenium 1)"),
    p(
        38,
        "Infrared B&W",
        &[BW, LANDSCAPE],
        "infrared(B&W IR Glow)",
    ),
    p(
        39,
        "Night Walk",
        &[CREATIVE],
        "night(Blue) + film_grain(03) + blur_vignette(01)",
    ),
];

/// Name of the "All Built-in" category, which lists every preset.
pub const ALL_BUILTIN: &str = "All Built-in";

/// The presets of a category (`ALL_BUILTIN` gives all 40), in number order.
pub fn in_category(category: &str) -> Vec<&'static BuiltinPreset> {
    PRESETS
        .iter()
        .filter(|p| category == ALL_BUILTIN || p.categories.contains(&category))
        .collect()
}

/// A preset by number, name or both: "014", "14", "Teal & Orange", "014 Teal & Orange" (case-insensitive).
pub fn find(query: &str) -> Option<&'static BuiltinPreset> {
    let q = query.trim();
    let (num, rest) = match q.split_once(' ') {
        Some((a, b)) if a.chars().all(|c| c.is_ascii_digit()) => (a.parse::<u16>().ok(), b.trim()),
        _ if q.chars().all(|c| c.is_ascii_digit()) && !q.is_empty() => (q.parse::<u16>().ok(), ""),
        _ => (None, q),
    };
    PRESETS.iter().find(|p| {
        num.is_none_or(|n| n == p.number) && (rest.is_empty() || p.name.eq_ignore_ascii_case(rest))
    })
}

/// Builds a stack from a recipe.
pub fn parse_recipe(recipe: &str) -> Result<Settings, PresetError> {
    let mut s = Settings::default();
    for item in recipe.split(" + ").map(str::trim).filter(|t| !t.is_empty()) {
        add_item(&mut s, item)?;
    }
    Ok(s)
}

fn syntax(item: &str) -> PresetError {
    PresetError::Syntax(item.to_string())
}

fn add_item(s: &mut Settings, item: &str) -> Result<(), PresetError> {
    // Trailing "@Mode:mix".
    let (body, blend) = match item.rsplit_once(" @") {
        Some((b, m)) => (b.trim(), Some(parse_blend(m).ok_or_else(|| syntax(item))?)),
        None => (item, None),
    };
    let open = body.find(['(', '{']).unwrap_or(body.len());
    let id = body[..open].trim();
    let kind = FilterKind::from_id(id).ok_or_else(|| PresetError::MissingFilter(id.to_string()))?;
    let arg = &body[open..];
    let mut look = 0;
    let mut overrides: Vec<(String, f64)> = Vec::new();
    if let Some(inner) = arg.strip_prefix('(').and_then(|a| a.strip_suffix(')')) {
        look = kind.look_index(inner).ok_or_else(|| syntax(item))?;
    } else if let Some(inner) = arg.strip_prefix('{').and_then(|a| a.strip_suffix('}')) {
        for kv in inner.split(',') {
            let (k, v) = kv.split_once(':').ok_or_else(|| syntax(item))?;
            let v: f64 = v.trim().parse().map_err(|_| syntax(item))?;
            overrides.push((k.trim().to_string(), v));
        }
    } else if !arg.is_empty() {
        return Err(syntax(item));
    }
    s.add_look(kind, look).map_err(|_| syntax(item))?;
    let f = s.stack.last_mut().expect("just added");
    if !overrides.is_empty() {
        let mut v = f.params.to_value();
        let obj = v.as_object_mut().ok_or_else(|| syntax(item))?;
        for (k, val) in overrides {
            if !obj.contains_key(&k) {
                return Err(syntax(item));
            }
            obj.insert(k, serde_json::json!(val));
        }
        f.params = kind.parse_params(v).map_err(|_| syntax(item))?;
    }
    if let Some((mode, mix)) = blend {
        f.blend = mode;
        f.mix = mix;
    }
    f.clamp();
    Ok(())
}

/// "Screen:60" → (Screen, 60).
fn parse_blend(m: &str) -> Option<(BlendMode, f32)> {
    let (name, mix) = m.trim().trim_start_matches('@').split_once(':')?;
    let norm = |s: &str| -> String {
        s.chars()
            .filter(|c| c.is_ascii_alphanumeric())
            .map(|c| c.to_ascii_lowercase())
            .collect()
    };
    let want = norm(name);
    let mode = BlendMode::ALL
        .iter()
        .copied()
        .find(|b| norm(b.name()) == want)?;
    Some((mode, mix.trim().parse().ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::FilterParams;

    /// Phase 6 acceptance: the category counts of §8.1 ("All Built-in" lists all 40; 000 Neutral is in no
    /// other category).
    #[test]
    fn category_counts() {
        let counts: alloc::vec::Vec<(&str, usize)> = CATEGORIES
            .iter()
            .map(|c| {
                (
                    *c,
                    PRESETS.iter().filter(|p| p.categories.contains(c)).count(),
                )
            })
            .collect();
        assert_eq!(
            counts,
            [
                (BASIC, 9),
                (ARCH, 5),
                (COLOR, 9),
                (CONTRAST, 7),
                (CREATIVE, 11),
                (LANDSCAPE, 9),
                (PORTRAIT, 6),
                (VINTAGE, 7),
                (BW, 5),
            ]
        );
        assert_eq!(in_category(ALL_BUILTIN).len(), 40);
        assert_eq!(in_category(VINTAGE).len(), 7);
    }

    #[test]
    fn numbers_are_000_to_039() {
        assert_eq!(PRESETS.len(), 40);
        for (i, p) in PRESETS.iter().enumerate() {
            assert_eq!(p.number as usize, i);
        }
    }

    #[test]
    fn find_by_number_name_or_both() {
        assert_eq!(find("014").map(|p| p.number), Some(14));
        assert_eq!(find("14").map(|p| p.number), Some(14));
        assert_eq!(find("teal & orange").map(|p| p.number), Some(14));
        assert_eq!(find("014 Teal & Orange").map(|p| p.number), Some(14));
        assert_eq!(find("015 Teal & Orange"), None);
        assert_eq!(find("000").unwrap().build().unwrap(), Settings::default());
    }

    #[test]
    fn recipes_parse_or_name_a_missing_filter() {
        for p in PRESETS {
            match p.build() {
                Ok(s) => assert!(s.stack.len() <= 3, "{}", p.label()),
                Err(PresetError::MissingFilter(_)) => {}
                Err(e) => panic!("{}: {e}", p.label()),
            }
        }
    }

    /// Every filter is built (phase 4), so all 40 presets make a stack.
    #[test]
    fn every_preset_builds() {
        for p in PRESETS {
            assert!(parse_recipe(p.recipe).is_ok(), "{}", p.label());
        }
    }

    #[test]
    fn overrides_looks_and_blends() {
        let s = parse_recipe("global{contrast: 15, saturation: -5} + hsl(Blue Sky) @Soft Light:40")
            .unwrap();
        let FilterParams::Global(g) = &s.stack[0].params else {
            panic!()
        };
        assert_eq!((g.contrast, g.saturation), (15.0, -5.0));
        assert_eq!(s.stack[1].params, FilterKind::Hsl.look(1).unwrap());
        assert_eq!(s.stack[1].blend, BlendMode::SoftLight);
        assert_eq!(s.stack[1].mix, 40.0);
        assert_eq!(s.stack[1].look, Some(2));
        assert!(matches!(
            parse_recipe("global{no_such: 1}"),
            Err(PresetError::Syntax(_))
        ));
        assert_eq!(
            parse_recipe("no_such_filter(01)"),
            Err(PresetError::MissingFilter("no_such_filter".into()))
        );
        // Gradient sliders are flattened into the filter's keys.
        let s = parse_recipe("grad_nd{shift: 20, rotation: 10}").unwrap();
        let FilterParams::GradNd(g) = &s.stack[0].params else {
            panic!()
        };
        assert_eq!(
            (g.upper, g.gradient.shift, g.gradient.rotation),
            (-50.0, 20.0, 10.0)
        );
        assert_eq!(
            parse_recipe("vignette(lens_darken_soft)").unwrap().stack[0].look,
            Some(1)
        );
    }
}
