//! Film Look: Modern · `film_modern` (BUILD_PLAN §6.21, guide p.292). The model is in [`super::film_look`].

super::film_look::film_filter!(
    "film_modern",
    "Film Look: Modern",
    292,
    crate::presets::films::MODERN,
    film_modern,
    FilmModern,
    [
        "Neg 100 Fine",
        "Neg 160 Portrait",
        "Neg 200 Everyday",
        "Neg 400 Vivid",
        "Neg 800 Night",
        "Slide 50 Vivid",
        "Slide 100 Natural",
        "Slide 64 Warm",
        "Slide 400 Push",
        "Cine 250 Daylight",
        "Cine 500 Tungsten",
        "Instant Color",
    ]
);
