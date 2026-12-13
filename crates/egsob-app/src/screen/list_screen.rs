// SPDX-License-Identifier: GPL-3.0-only
//! The list on the window: its keys, the mouse over its rows and what it shows: the channels
//! with their numbers and favourites (Chat Master D-250, D-251, D-257, D-269, D-305).

use std::iter;
use std::time::Instant;

use egsob_core::{Action, Channel, log};
use slint::{ModelRc, SharedString, VecModel};

use super::State;
use super::list::ROWS;
use super::settings_screen::SETTINGS_TITLE;
use crate::autoplay::Screen;
use crate::ui::Placeholder;

/// The heading of the list of every channel (D-305).
const ALL_CHANNELS: &str = "All channels";

/// The mouse over row `row` of the visible titles focuses that item, on the list (D-251).
pub(super) fn on_hover(state: &mut State, row: i32) {
    if state.autoplay.screen(Instant::now()) == Screen::List
        && !state.settings.is_open()
        && let Ok(row) = usize::try_from(row)
    {
        state.list.set(state.list.top() + row);
    }
}

/// What an action does on the list (D-250): Up/Down move the focus by one row, channel
/// up/down by one screen, OK plays the focused item or, on the last row, opens the settings
/// screen (D-269).
pub(super) fn on_list(state: &mut State, action: Action) {
    let page = ROWS.cast_signed();
    match action {
        Action::Up => state.list.step(-1),
        Action::Down => state.list.step(1),
        Action::ChannelUp => state.list.step(page),
        Action::ChannelDown => state.list.step(-page),
        Action::Ok if state.list.focus() == state.autoplay.titles().count() => {
            state.settings.open();
        }
        Action::Ok => state.autoplay.play(state.list.focus()),
        _ => {}
    }
}

/// Shows the list's visible titles, the last one `Settings`, and the focus (D-250, D-257,
/// D-269); the titles are set again only when the list scrolls. Writes `list shown` (D-252)
/// each time the list appears.
pub(super) fn show_list(window: &Placeholder, state: &mut State, screen: &Screen) {
    window.set_list_visible(*screen == Screen::List && !state.settings.is_open());
    if *screen != Screen::List || state.settings.is_open() {
        state.shown_top = None;
        return;
    }
    let top = state.list.top();
    if state.shown_top.is_none() {
        log::info("list shown");
        window.set_list_heading(ALL_CHANNELS.into());
    }
    if state.shown_top != Some(top) {
        let rows = (state.channels.iter().map(row)).chain(iter::once(SETTINGS_TITLE.to_owned()));
        let titles: Vec<SharedString> = (rows.skip(top).take(ROWS))
            .map(SharedString::from)
            .collect();
        window.set_list_titles(ModelRc::new(VecModel::from(titles)));
        state.shown_top = Some(top);
    }
    let focus = state.list.focus() - top;
    window.set_list_focus(i32::try_from(focus).unwrap_or_default());
}

/// A channel's row: its number, name and a star for a favourite.
fn row(channel: &Channel) -> String {
    let star = if channel.favourite { "  ★" } else { "" };
    format!("{}  {}{star}", channel.number, channel.name)
}

#[cfg(test)]
mod tests;
