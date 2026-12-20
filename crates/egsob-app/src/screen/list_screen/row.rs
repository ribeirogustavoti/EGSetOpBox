// SPDX-License-Identifier: GPL-3.0-only
//! A channel's row on Live TV (Chat Master D-383): its number, name and star, the initials
//! and the colour of its tile, and from the stored guide the programme now on, the next one,
//! the end and the progress.

use egsob_core::{Channel, OnAir};
use slint::SharedString;

use crate::screen::guide_grid::clock;
use crate::ui::ChannelRow;

/// The colours a tile can have (`InitialsTile` in `ui/tile.slint`).
const HUES: u32 = 8;

/// The row of `channel` with what is `on_air` at `at` (Unix seconds).
pub(super) fn channel_row(channel: &Channel, on_air: &OnAir, at: i64) -> ChannelRow {
    let now = on_air.now.as_ref();
    ChannelRow {
        number: channel.number.to_string().into(),
        name: channel.name.as_str().into(),
        initials: initials(&channel.name).into(),
        hue: hue(&channel.name),
        favourite: channel.favourite,
        programmes: programmes(on_air).into(),
        until: now.map_or_else(SharedString::new, |on| {
            format!("until {}", clock(on.stop)).into()
        }),
        progress: now.map_or(0.0, |on| share(on.share(at))),
    }
}

/// A row that only says `text`.
pub(super) fn message_row(text: &str) -> ChannelRow {
    ChannelRow {
        name: text.into(),
        ..ChannelRow::default()
    }
}

/// The programme now on and the next one: `<now>  ·  next: <next>`, or the one there is.
fn programmes(on_air: &OnAir) -> String {
    let now = on_air.now.as_ref().map(|on| on.title.clone());
    let next = (on_air.next.as_ref()).map(|on| format!("next: {}", on.title));
    let parts: Vec<String> = now.into_iter().chain(next).collect();
    parts.join("  ·  ")
}

/// The initials of `name`: of its first two words that start with a capital or a digit, or
/// the first two letters of its only one.
fn initials(name: &str) -> String {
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
fn hue(name: &str) -> i32 {
    let sum = (name.bytes()).fold(0_u32, |sum, byte| {
        sum.wrapping_mul(31).wrapping_add(u32::from(byte))
    });
    i32::try_from(sum % HUES).unwrap_or_default()
}

/// `share` (0 to 1) for the window.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a share from 0 to 1 fits in f32"
)]
fn share(share: f64) -> f32 {
    share as f32
}

#[cfg(test)]
mod tests;
