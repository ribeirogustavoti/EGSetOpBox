// SPDX-License-Identifier: GPL-3.0-only
//! What the coloured tile of a channel or an add-on shows (Chat Master D-395): the initials
//! of its name, and a colour taken from it.

/// The colours a tile can have (`InitialsTile` in `ui/tile.slint`).
const HUES: u32 = 8;

/// The initials of `name`: of its first two words that start with a capital or a digit, or
/// the first two letters of its only one.
pub(super) fn initials(name: &str) -> String {
    let words: Vec<&str> = (name.split_whitespace())
        .filter(|word| !word.starts_with(char::is_lowercase))
        .collect();
    let letters: String = match words[..] {
        [] => name.trim().chars().take(2).collect(),
        [word] => word.chars().take(2).collect(),
        [first, second, ..] => (first.chars().take(1))
            .chain(second.chars().take(1))
            .collect(),
    };
    letters.to_uppercase()
}

/// The colour of `name`'s tile, always the same one for a name.
pub(super) fn hue(name: &str) -> i32 {
    let sum = (name.bytes()).fold(0_u32, |sum, byte| {
        sum.wrapping_mul(31).wrapping_add(u32::from(byte))
    });
    i32::try_from(sum % HUES).unwrap_or_default()
}

#[cfg(test)]
mod tests;
