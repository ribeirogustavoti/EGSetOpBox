// SPDX-License-Identifier: GPL-3.0-only
//! The list after an add-on is enabled or disabled in Settings (Chat Master D-289).

use super::State;
use super::list::ListFocus;

/// Puts the enabled add-ons' channels after the test items at once and keeps the list's
/// focus on its last row, Settings.
pub(super) fn relist(state: &mut State) {
    let items = state.settings.addon_items();
    state.autoplay.replace_after(state.kept, items);
    state.list = ListFocus::new(state.autoplay.titles().count() + 1);
    state.list.set(usize::MAX);
}
