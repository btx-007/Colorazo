//! Film Look: Faded · `film_faded` (BUILD_PLAN §6.20, guide p.292). The model is in [`super::film_look`].

super::film_look::film_filter!(
    "film_faded",
    "Film Look: Faded",
    292,
    crate::presets::films::FADED,
    film_faded,
    FilmFaded,
    ["Faded 1", "Faded 2 Warm", "Faded 3 Cool", "Faded 4 Green"]
);
