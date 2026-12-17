// SPDX-License-Identifier: GPL-3.0-only
//! The sections the sidebar opens (M11), and the keys on them: Add-ons and Settings, or
//! Home.

use egsob_core::Action;

use super::sidebar::Entry;
use super::{State, home_screen, relist};

/// Opens `entry`'s section: Live TV, Add-ons or Settings, or one of Home's (D-327, D-342).
pub(super) fn open(state: &mut State, entry: Entry) {
    match entry {
        Entry::Settings => state.settings.open(),
        Entry::Addons => state.settings.open_addons(),
        Entry::LiveTv => {
            state.settings.close();
            state.home.close();
        }
        entry => {
            state.settings.close();
            state.home.show_section(entry);
        }
    }
}

/// Does `action` on Add-ons or Settings (an add-on turned on or off lists the channels
/// again), or on Home; false when the list's section shows.
pub(super) fn on_sections(state: &mut State, action: Action) -> bool {
    if state.settings.is_open() {
        if state.settings.act(action) {
            relist::relist(state);
        }
        return true;
    }
    if state.home.is_open() {
        home_screen::act(state, action);
        return true;
    }
    false
}
