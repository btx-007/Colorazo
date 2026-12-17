//! Film Look: Toy Camera · `film_toy` (BUILD_PLAN §6.22, guide p.293). The model is in [`super::film_look`].

super::film_look::film_filter!(
    "film_toy",
    "Film Look: Toy Camera",
    293,
    crate::presets::films::TOY,
    film_toy,
    FilmToy,
    [
        "Toy 1",
        "Toy 2 Cross",
        "Toy 3 Pastel",
        "Toy 4 Red",
        "Toy 5 Leak"
    ]
);
