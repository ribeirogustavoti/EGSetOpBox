// SPDX-License-Identifier: GPL-3.0-only
//! The journal line for an item that did not play (Chat Master D-399): its title and the
//! reason the error screen shows, without the addresses a reason can hold.

use egsob_core::log;

use crate::autoplay::{AutoPlay, Screen};

/// What an address in a reason is written as.
const ADDRESS: &str = "<address>";

/// Writes why the item failed when `screen` is its error screen.
pub(super) fn log_failure(screen: &Screen) {
    if let Screen::Error { title, reason } = screen {
        log::warn(&failure_line(title, reason));
    }
}

/// Writes that the channel stopped by itself and is opened again (Chat Master D-409).
pub(super) fn log_reopening(autoplay: &mut AutoPlay) {
    if autoplay.take_reopening() {
        log::warn(&format!("stopped, opening again: {}", autoplay.title()));
    }
}

/// The journal line for the item `title` that failed because of `reason`.
fn failure_line(title: &str, reason: &str) -> String {
    let words: Vec<&str> = (reason.split_whitespace())
        .map(|word| if word.contains("://") { ADDRESS } else { word })
        .collect();
    format!("not playing: {title}: {}", words.join(" "))
}

#[cfg(test)]
mod tests;
