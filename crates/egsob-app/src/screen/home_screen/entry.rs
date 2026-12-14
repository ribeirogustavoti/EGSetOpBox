// SPDX-License-Identifier: GPL-3.0-only
//! The text-entry screen over Home (Chat Master D-270, D-331, D-342), for Search's text: the
//! keys, a USB keyboard and the mouse act on it while it is open; Done searches.

use egsob_core::Action;

use super::super::State;
use super::super::entry_screen::EntryOutcome;
use super::super::home::{Page, Search};
use super::{HomeScreen, show_page};
use crate::ui::Placeholder;

/// Does `action` on Home's text-entry screen; false when it is not open.
pub(super) fn act(state: &mut State, action: Action) -> bool {
    let Some(entry) = &mut state.home.entry else {
        return false;
    };
    let outcome = entry.act(action);
    finish(state, outcome);
    true
}

/// Takes what a USB keyboard typed on Home's text-entry screen (D-270).
pub(in super::super) fn typed(state: &mut State, text: &str) {
    if let Some(entry) = &mut state.home.entry {
        let outcome = entry.typed(text);
        finish(state, outcome);
    }
}

/// The mouse is over key `index` of Home's text-entry screen (D-251).
pub(in super::super) fn hover_key(state: &mut State, index: i32) {
    if let (Some(entry), Ok(index)) = (&mut state.home.entry, usize::try_from(index)) {
        entry.hover(index);
    }
}

/// Closes the text-entry screen on Done, searching for the text (D-331), or on Cancel.
fn finish(state: &mut State, outcome: EntryOutcome) {
    match outcome {
        EntryOutcome::Stay => {}
        EntryOutcome::Cancel => state.home.entry = None,
        EntryOutcome::Done(text) => {
            state.home.entry = None;
            let (search, query) = Search::new(text);
            show_page(&mut state.home, Page::Search(search), query);
        }
    }
}

/// Shows Home's text-entry screen when it is open, and hides it otherwise.
pub(super) fn show(window: &Placeholder, home: &HomeScreen) {
    window.set_entry_visible(home.entry.is_some());
    if let Some(entry) = &home.entry {
        entry.show(window);
    }
}
