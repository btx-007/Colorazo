//! Film tables of the Film Looks (BUILD_PLAN §6.20–6.23): one row per film.

/// One film: the values its "Film details" are loaded with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Film {
    pub name: &'static str,
    /// Per-channel gamma (R, G, B).
    pub gamma: [f32; 3],
    /// Black lift 0..0.3.
    pub lift: f32,
    /// Contrast, %.
    pub contrast: f32,
    /// Saturation, %.
    pub saturation: f32,
    /// Shadow tint (hue, amount %).
    pub shadow: (f32, f32),
    /// Highlight tint (hue, amount %).
    pub highlight: (f32, f32),
    /// Fade, %.
    pub fade: f32,
    /// Grain, %.
    pub grain: f32,
    /// Vignette, −100..0 %.
    pub vignette: f32,
}

#[allow(clippy::too_many_arguments)]
const fn f(
    name: &'static str,
    gamma: [f32; 3],
    lift: f32,
    contrast: f32,
    saturation: f32,
    shadow: (f32, f32),
    highlight: (f32, f32),
    fade: f32,
    grain: f32,
    vignette: f32,
) -> Film {
    Film {
        name,
        gamma,
        lift,
        contrast,
        saturation,
        shadow,
        highlight,
        fade,
        grain,
        vignette,
    }
}

/// `—·0` in the plan's table: no tint.
const NONE: (f32, f32) = (0.0, 0.0);

#[rustfmt::skip]
pub const FADED: &[Film] = &[
    f("Faded 1", [1.00, 1.00, 1.05], 0.06, -20.0, -30.0, (200.0, 15.0), (40.0, 15.0), 45.0, 15.0, 0.0),
    f("Faded 2 Warm", [0.95, 1.00, 1.10], 0.08, -25.0, -25.0, (30.0, 10.0), (45.0, 25.0), 55.0, 20.0, 0.0),
    f("Faded 3 Cool", [1.05, 1.00, 0.95], 0.05, -15.0, -35.0, (210.0, 25.0), (180.0, 10.0), 40.0, 15.0, 0.0),
    f("Faded 4 Green", [1.05, 0.95, 1.05], 0.07, -20.0, -30.0, (140.0, 20.0), (60.0, 15.0), 50.0, 20.0, 0.0),
];

#[rustfmt::skip]
pub const MODERN: &[Film] = &[
    f("Neg 100 Fine", [1.00, 1.00, 1.00], 0.01, 5.0, 5.0, NONE, NONE, 0.0, 5.0, 0.0),
    f("Neg 160 Portrait", [0.98, 1.00, 1.04], 0.02, -10.0, -10.0, (200.0, 5.0), (30.0, 8.0), 5.0, 8.0, 0.0),
    f("Neg 200 Everyday", [0.96, 1.00, 1.06], 0.02, 5.0, 10.0, (220.0, 6.0), (40.0, 10.0), 0.0, 12.0, 0.0),
    f("Neg 400 Vivid", [0.97, 1.00, 1.03], 0.02, 15.0, 20.0, NONE, (45.0, 6.0), 0.0, 20.0, 0.0),
    f("Neg 800 Night", [1.00, 0.98, 0.96], 0.03, 10.0, 5.0, (180.0, 10.0), (35.0, 10.0), 5.0, 35.0, 0.0),
    f("Slide 50 Vivid", [1.02, 0.98, 1.00], 0.00, 30.0, 40.0, (230.0, 8.0), NONE, 0.0, 5.0, 0.0),
    f("Slide 100 Natural", [1.00, 1.00, 1.00], 0.00, 20.0, 15.0, (220.0, 5.0), NONE, 0.0, 6.0, 0.0),
    f("Slide 64 Warm", [0.94, 1.00, 1.08], 0.00, 25.0, 20.0, NONE, (40.0, 12.0), 0.0, 8.0, 0.0),
    f("Slide 400 Push", [1.00, 1.00, 0.96], 0.01, 35.0, 10.0, (200.0, 12.0), (50.0, 8.0), 0.0, 25.0, 0.0),
    f("Cine 250 Daylight", [1.00, 1.00, 1.00], 0.03, -5.0, -5.0, (190.0, 10.0), (35.0, 10.0), 10.0, 15.0, 0.0),
    f("Cine 500 Tungsten", [1.06, 1.00, 0.92], 0.03, -5.0, -10.0, (200.0, 15.0), (30.0, 5.0), 10.0, 22.0, 0.0),
    f("Instant Color", [0.95, 1.00, 1.05], 0.06, -15.0, -15.0, (170.0, 15.0), (50.0, 15.0), 25.0, 10.0, 0.0),
];

#[rustfmt::skip]
pub const TOY: &[Film] = &[
    f("Toy 1", [1.05, 0.95, 1.10], 0.04, 30.0, 35.0, (180.0, 20.0), (50.0, 25.0), 10.0, 25.0, -50.0),
    f("Toy 2 Cross", [1.15, 0.90, 1.20], 0.05, 35.0, 30.0, (160.0, 30.0), (55.0, 20.0), 5.0, 25.0, -60.0),
    f("Toy 3 Pastel", [0.95, 1.00, 1.05], 0.10, -10.0, 10.0, (300.0, 15.0), (60.0, 20.0), 40.0, 20.0, -35.0),
    f("Toy 4 Red", [0.90, 1.05, 1.10], 0.04, 25.0, 25.0, (330.0, 15.0), (20.0, 25.0), 10.0, 30.0, -55.0),
    f("Toy 5 Leak", [0.95, 1.00, 1.10], 0.06, 20.0, 20.0, (200.0, 10.0), (25.0, 35.0), 15.0, 25.0, -45.0),
];

#[rustfmt::skip]
pub const EARLY: &[Film] = &[
    f("Early 1", [0.95, 1.00, 1.15], 0.04, 10.0, -20.0, (190.0, 10.0), (45.0, 20.0), 20.0, 20.0, 0.0),
    f("Early 2 Two-Strip", [1.00, 1.05, 1.40], 0.03, 15.0, -35.0, (180.0, 25.0), (20.0, 20.0), 15.0, 20.0, 0.0),
    f("Early 3 Warm Print", [0.90, 1.00, 1.20], 0.06, 0.0, -30.0, (30.0, 10.0), (40.0, 30.0), 30.0, 25.0, 0.0),
    f("Early 4 Magenta Shift", [0.92, 1.10, 1.10], 0.05, 5.0, -25.0, (320.0, 15.0), (340.0, 15.0), 25.0, 20.0, 0.0),
    f("Early 5 Cyan Shift", [1.12, 0.98, 0.95], 0.05, 5.0, -25.0, (190.0, 20.0), (180.0, 10.0), 20.0, 20.0, 0.0),
    f("Early 6 Faded Album", [0.95, 1.02, 1.15], 0.10, -20.0, -45.0, (40.0, 10.0), (45.0, 25.0), 50.0, 25.0, 0.0),
];

/// A film of a family by name (case-insensitive).
pub fn find(family: &'static [Film], name: &str) -> Option<&'static Film> {
    family.iter().find(|f| f.name.eq_ignore_ascii_case(name))
}
