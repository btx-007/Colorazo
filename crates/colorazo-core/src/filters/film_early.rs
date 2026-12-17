//! Film Look: Early Color · `film_early` (BUILD_PLAN §6.23, guide p.293). The model is in [`super::film_look`].

super::film_look::film_filter!(
    "film_early",
    "Film Look: Early Color",
    293,
    crate::presets::films::EARLY,
    film_early,
    FilmEarly,
    [
        "Early 1",
        "Early 2 Two-Strip",
        "Early 3 Warm Print",
        "Early 4 Magenta Shift",
        "Early 5 Cyan Shift",
        "Early 6 Faded Album",
    ]
);
