// SPDX-License-Identifier: GPL-3.0-only
//! A channel's row on Live TV (Chat Master D-305).

use egsob_core::Channel;

/// A channel's row: its number and name; the window draws a favourite's star after it
/// (D-340).
pub(super) fn row(channel: &Channel) -> String {
    format!("{}  {}", channel.number, channel.name)
}

#[cfg(test)]
mod tests;
