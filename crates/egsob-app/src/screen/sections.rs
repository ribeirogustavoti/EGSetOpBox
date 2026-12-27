// SPDX-License-Identifier: GPL-3.0-only
//! The sections the sidebar opens (M11), the mouse on the sidebar, and the keys on them:
//! the sidebar's keys off Home (Up/Down show an entry's section, D-492; OK opens it, Right
//! gives the focus back to the section shown, Back goes to Home), then those of Add-ons and
//! Settings, or Home's.

use egsob_core::Action;

use super::sidebar::{Entry, MENU, Outcome};
use super::{State, home_screen, relist};

/// Opens `entry`'s section: Live TV, Add-ons or Settings, or one of Home's (D-327, D-342).
pub(super) fn open(state: &mut State, entry: Entry) {
    state.sidebar.clear();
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

/// Shows `entry`'s section with the focus left on the sidebar, on `entry` (Up/Down on the
/// sidebar, D-492): Home's menu has it on Home, Movies, Series and Search, where Search's
/// text entry opens at once; the sidebar has it on the others.
pub(super) fn show(state: &mut State, entry: Entry) {
    open(state, entry);
    match entry {
        Entry::LiveTv | Entry::Addons | Entry::Settings => state.sidebar.focus_on(entry),
        Entry::Home | Entry::Movies | Entry::Series | Entry::Search => {
            state.home.focus_sidebar(entry);
        }
    }
}

/// Does `action` on the sidebar, Add-ons or Settings (an add-on turned on or off lists the
/// channels again; Back on the categories gives the sidebar the focus), or Home; false when
/// the list's section shows and the sidebar does not have the focus.
pub(super) fn on_sections(state: &mut State, action: Action) -> bool {
    if act(state, action) {
        return true;
    }
    if state.settings.is_open() {
        if state.settings.act(action) {
            relist::relist(state);
        }
        if state.settings.take_leaving() {
            focus_sidebar(state);
        }
        return true;
    }
    if state.home.is_open() {
        home_screen::act(state, action);
        return true;
    }
    false
}

/// Does `action` when the sidebar has the focus off Home; false when it does not take it.
fn act(state: &mut State, action: Action) -> bool {
    let Some(outcome) = state.sidebar.act(action) else {
        return false;
    };
    match outcome {
        Outcome::Stay | Outcome::Leave => {}
        Outcome::Show(entry) => show(state, entry),
        Outcome::Open(entry) => open(state, entry),
        Outcome::Home => {
            open(state, Entry::Home);
            state.home.focus_sidebar(Entry::Home);
        }
    }
    true
}

/// Back on Live TV, or on the categories of Add-ons or Settings: the sidebar takes the
/// focus, on the entry of the section shown.
pub(super) fn focus_sidebar(state: &mut State) {
    let entry = if state.settings.is_addons() {
        Entry::Addons
    } else if state.settings.is_open() {
        Entry::Settings
    } else {
        Entry::LiveTv
    };
    state.sidebar.focus_on(entry);
}

/// The mouse is over entry `index` of the sidebar (D-251): it takes the focus there.
pub(super) fn hover(state: &mut State, index: i32) {
    let Some(entry) = usize::try_from(index).ok().and_then(|at| MENU.get(at)) else {
        return;
    };
    if state.home.is_open() && !state.settings.is_open() {
        state.home.focus_sidebar(*entry);
    } else {
        state.sidebar.focus_on(*entry);
    }
}
