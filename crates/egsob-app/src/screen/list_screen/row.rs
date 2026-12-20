// SPDX-License-Identifier: GPL-3.0-only
//! A channel's row on Live TV (Chat Master D-383): its number, name and star, the initials
//! and the colour of its tile, and from the stored guide the programme now on, the next one,
//! the end and the progress.

use egsob_core::{Channel, OnAir};
use slint::SharedString;

use crate::screen::guide_grid::clock;
use crate::screen::tile::{hue, initials};
use crate::ui::ChannelRow;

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
