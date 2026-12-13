// SPDX-License-Identifier: GPL-3.0-only
//! The list after an add-on is enabled or disabled in Settings (Chat Master D-289, D-305).

use egsob_core::{Channel, TestItem};

use super::State;
use super::list::ListFocus;

/// Makes the channel list again at once and keeps the list's focus on its last row,
/// Settings.
pub(super) fn relist(state: &mut State) {
    state.channels = state.settings.channels(&state.tests);
    state.autoplay.replace_after(0, items(&state.channels));
    state.list = ListFocus::new(state.autoplay.titles().count() + 1);
    state.list.set(usize::MAX);
}

/// What auto-play plays for `channels`: each one's name and source.
pub(super) fn items(channels: &[Channel]) -> Vec<TestItem> {
    (channels.iter())
        .map(|channel| TestItem {
            title: channel.name.clone(),
            source: channel.source.clone(),
        })
        .collect()
}
