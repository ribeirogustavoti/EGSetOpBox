// SPDX-License-Identifier: GPL-3.0-only
//! The list on the window: its keys, the mouse over its rows and what it shows: the channels
//! with their numbers, favourites and the programme now on (Chat Master D-250, D-251, D-257,
//! D-305, D-311); the group shown is the frame's title and Back puts the focus on the
//! sidebar (M11).

use std::time::{Instant, SystemTime, UNIX_EPOCH};

use egsob_core::{Action, Channel, Store, log};
use slint::{ModelRc, SharedString, VecModel};

use super::groups::Groups;
use super::list::ListFocus;
use super::{State, guide_grid, sections};
use crate::autoplay::Screen;
use crate::ui::Placeholder;

/// Rows that fit on the screen (D-257).
pub(super) const ROWS: usize = 8;

/// The list's only row when no add-on gives a channel (D-373); the add-ons are in their own
/// section (M11).
const NO_CHANNELS: &str = "No channels: turn an add-on on in Add-ons";

/// The mouse over row `row` of the visible titles focuses that item, on the list (D-251).
pub(super) fn on_hover(state: &mut State, row: i32) {
    if state.autoplay.screen(Instant::now()) == Screen::List
        && !state.settings.is_open()
        && state.guide_grid.is_none()
        && let Ok(row) = usize::try_from(row)
    {
        state.sidebar.clear();
        state.list.set(state.list.top() + row);
    }
}

/// What an action does on the list (D-250, D-305, D-308): Up/Down move the focus by one row,
/// channel up/down by one screen, Left/Right show the previous or next group, the favourite
/// key marks or unmarks the focused channel, OK plays the focused channel, Back puts the
/// focus on the sidebar (M11).
pub(super) fn on_list(state: &mut State, action: Action) {
    let page = ROWS.cast_signed();
    let visible = state.groups.visible(&state.channels);
    match action {
        Action::Up => state.list.step(-1),
        Action::Down => state.list.step(1),
        Action::ChannelUp => state.list.step(page),
        Action::ChannelDown => state.list.step(-page),
        Action::Left | Action::Right => {
            let by = if action == Action::Left { -1 } else { 1 };
            state.groups.step(&state.channels, by);
            reset(state);
        }
        Action::Favourite => {
            if let Some(index) = visible.get(state.list.focus()) {
                toggle_favourite(state, *index);
            }
        }
        Action::Ok => {
            if let Some(index) = visible.get(state.list.focus()) {
                state.autoplay.play(*index);
            }
        }
        Action::Back => sections::focus_sidebar(state),
        _ => {}
    }
}

/// Marks channel `index` as a favourite, or unmarks it, when the store takes it; the focus
/// stays on the same row (or the last one, when the channel left the group shown).
fn toggle_favourite(state: &mut State, index: usize) {
    let favourite = !state.channels[index].favourite;
    if state
        .settings
        .set_favourite(&state.channels[index], favourite)
    {
        state.channels[index].favourite = favourite;
        let focus = state.list.focus();
        reset(state);
        state.list.set(focus);
    }
}

/// A new list focus on the first row of the group shown, and its titles shown again.
pub(super) fn reset(state: &mut State) {
    let rows = state.groups.visible(&state.channels).len();
    state.list = ListFocus::new(rows, ROWS);
    state.shown_top = None;
}

/// Focuses the channel playing when it is in the group shown, else the first row (Back from
/// the video, D-250).
pub(super) fn focus_current(state: &mut State) {
    let visible = state.groups.visible(&state.channels);
    let current = state.autoplay.index();
    state.list.set(
        visible
            .iter()
            .position(|index| *index == current)
            .unwrap_or(0),
    );
}

/// Goes to the channel with `number` typed at `now` (D-307): on the list the focus moves to
/// it (showing every channel when it is not in the group shown), elsewhere it plays; an
/// unknown number is shown instead.
pub(super) fn go_to(state: &mut State, number: u32, on_list: bool, now: Instant) {
    let Some(index) = state
        .channels
        .iter()
        .position(|channel| channel.number == number)
    else {
        state.digits.unknown(number, now);
        return;
    };
    if !on_list {
        state.autoplay.play(index);
        return;
    }
    if !state.groups.visible(&state.channels).contains(&index) {
        state.groups = Groups::default();
        reset(state);
    }
    let visible = state.groups.visible(&state.channels);
    state.list.set(
        visible
            .iter()
            .position(|shown| *shown == index)
            .unwrap_or(0),
    );
}

/// Plays the channel `by` places after the one playing within the group shown, or the next
/// channel when the one playing is not in it (CH+/CH−, D-307).
pub(super) fn zap(state: &mut State, by: isize) {
    match state
        .groups
        .zap(&state.channels, state.autoplay.index(), by)
    {
        Some(index) => state.autoplay.play(index),
        None if by < 0 => state.autoplay.previous(),
        None => state.autoplay.next(),
    }
}

/// Shows the list's visible titles, or that there are no channels (D-373), the programme now
/// on each channel and the focus (D-250, D-257, D-311); the rows are set again only when the
/// list scrolls, a new guide is stored or a new minute begins. Writes `list shown` (D-252)
/// each time the list appears.
pub(super) fn show_list(window: &Placeholder, state: &mut State, screen: &Screen) {
    let on_list = *screen == Screen::List && !state.settings.is_open() && !state.home.is_open();
    guide_grid::show(window, state, on_list);
    window.set_list_visible(on_list);
    if !on_list {
        state.shown_top = None;
        return;
    }
    let top = state.list.top();
    if state.shown_top.is_none() {
        log::info("list shown");
    }
    let at = unix_now();
    if state.guide.rows_due(at) || state.shown_top != Some(top) {
        let visible = state.groups.visible(&state.channels);
        let channels = visible.iter().map(|index| row(&state.channels[*index]));
        let none = (state.channels.is_empty()).then(|| NO_CHANNELS.to_owned());
        let rows = channels.chain(none);
        let titles: Vec<SharedString> = (rows.skip(top).take(ROWS))
            .map(SharedString::from)
            .collect();
        window.set_list_titles(ModelRc::new(VecModel::from(titles)));
        let stars: Vec<bool> = (visible.iter().skip(top).take(ROWS))
            .map(|index| state.channels[*index].favourite)
            .collect();
        window.set_list_stars(ModelRc::new(VecModel::from(stars)));
        let nows: Vec<SharedString> = (visible.iter().skip(top).take(ROWS))
            .map(|index| now_on(state.settings.store(), &state.channels[*index], at).into())
            .collect();
        window.set_list_nows(ModelRc::new(VecModel::from(nows)));
        state.shown_top = Some(top);
    }
    let focus = state.list.focus() - top;
    window.set_list_focus(i32::try_from(focus).unwrap_or_default());
}

/// The time now in Unix seconds.
pub(super) fn unix_now() -> i64 {
    let since = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    i64::try_from(since.as_secs()).unwrap_or_default()
}

/// The title of the programme on `channel` at `at` (Unix seconds); empty without a store or
/// a programme (D-311).
pub(super) fn now_on(store: Option<&Store>, channel: &Channel, at: i64) -> String {
    (store.and_then(|store| store.programmes(channel, at, at + 1).ok()))
        .and_then(|programmes| programmes.into_iter().next())
        .map_or_else(String::new, |programme| programme.title)
}

/// A channel's row: its number and name; the window draws a favourite's star after it
/// (D-340).
fn row(channel: &Channel) -> String {
    format!("{}  {}", channel.number, channel.name)
}

#[cfg(test)]
mod tests;
