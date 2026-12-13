// SPDX-License-Identifier: GPL-3.0-only
//! The group the list shows (Chat Master D-305, D-307): every channel, the favourites, or
//! one group; Left/Right cycle them and CH+/CH− zap within the one shown.

use egsob_core::Channel;

/// The heading of the list of every channel.
pub const ALL_CHANNELS: &str = "All channels";

/// The heading of the list of the favourites.
pub const FAVOURITES: &str = "Favourites";

/// The group shown: `None` for every channel.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Groups {
    current: Option<String>,
}

impl Groups {
    /// The heading of the group shown.
    pub fn name(&self) -> &str {
        self.current.as_deref().unwrap_or(ALL_CHANNELS)
    }

    /// Shows the group `by` places after the one shown (before it when negative), wrapping:
    /// every channel, the favourites, then the groups of `channels` in order of their lowest
    /// number.
    pub fn step(&mut self, channels: &[Channel], by: isize) {
        let mut names = vec![ALL_CHANNELS, FAVOURITES];
        for channel in channels {
            if !names.contains(&channel.group.as_str()) {
                names.push(&channel.group);
            }
        }
        let at = names
            .iter()
            .position(|name| *name == self.name())
            .unwrap_or(0);
        let next = (at.cast_signed() + by).rem_euclid(names.len().cast_signed());
        let name = names[next.cast_unsigned()];
        self.current = (name != ALL_CHANNELS).then(|| name.to_owned());
    }

    /// The indices in `channels` of the channels shown, in order.
    pub fn visible(&self, channels: &[Channel]) -> Vec<usize> {
        (channels.iter().enumerate())
            .filter(|(_, channel)| match self.current.as_deref() {
                None => true,
                Some(FAVOURITES) => channel.favourite,
                Some(group) => channel.group == group,
            })
            .map(|(index, _)| index)
            .collect()
    }

    /// The index in `channels` of the channel shown `by` places after channel `current`
    /// (before it when negative), wrapping; `None` when `current` is not shown.
    pub fn zap(&self, channels: &[Channel], current: usize, by: isize) -> Option<usize> {
        let visible = self.visible(channels);
        let at = visible.iter().position(|index| *index == current)?;
        let next = (at.cast_signed() + by).rem_euclid(visible.len().cast_signed());
        Some(visible[next.cast_unsigned()])
    }
}

#[cfg(test)]
mod tests;
