// SPDX-License-Identifier: GPL-3.0-only
//! The initials and the colour of a tile.

use super::{HUES, hue, initials};

#[test]
fn the_initials_are_of_the_first_two_words_without_a_small_letter() {
    let cases = [
        ("Jovem Pan News", "JP"),
        ("Euronews em Português", "EP"),
        ("France 24", "F2"),
        ("Euronews", "EU"),
        ("euronews", "EU"),
        ("  La   Une ", "LU"),
        ("", ""),
    ];
    for (name, expected) in cases {
        assert_eq!(initials(name), expected, "{name:?}");
    }
}

#[test]
fn the_colour_of_a_name_stays_the_same_and_is_one_of_the_tiles() {
    let names = [
        "",
        "One",
        "La Une",
        "Jovem Pan News",
        "Euronews em Português",
    ];
    for name in names {
        let colour = hue(name);
        assert_eq!(colour, hue(name));
        assert!((0..HUES.cast_signed()).contains(&colour), "{name:?}");
    }
    assert_ne!(hue("a"), hue("b"));
}
