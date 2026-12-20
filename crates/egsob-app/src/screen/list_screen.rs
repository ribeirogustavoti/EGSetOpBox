// SPDX-License-Identifier: GPL-3.0-only
//! The list on the window: its keys, the mouse over its rows and what it shows: the channels
//! with their numbers, favourites and programmes (Chat Master D-250, D-251, D-305, D-311,
//! D-383); the group shown is the frame's title and Back puts the focus on the
//! sidebar (M11).

use std::time::{Instant, SystemTime, UNIX_EPOCH};

use egsob_core::{Action, Channel, OnAir, Store, log};
use slint::{ModelRc, VecModel};

use super::groups::Groups;
use super::list::ListFocus;
use super::{State, sections};
use crate::autoplay::Screen;
use crate::ui::{ChannelRow, Placeholder};

mod row;

use row::{channel_row, message_row};

/// Rows that fit on the screen (D-395).
pub(super) const ROWS: usize = 6;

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

/// Shows the list's visible rows with their programmes, or that there are no channels
/// (D-373), and the focus (D-250, D-311, D-383); the rows are set again only when the
/// list scrolls, a new guide is stored or a new minute begins. Writes `list shown` (D-252)
/// each time the list appears.
pub(super) fn show_list(window: &Placeholder, state: &mut State, screen: &Screen) {
    let on_list = *screen == Screen::List && !state.settings.is_open() && !state.home.is_open();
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
        let store = state.settings.store();
        let mut rows: Vec<ChannelRow> = (visible.iter().skip(top).take(ROWS))
            .map(|index| {
                let channel = &state.channels[*index];
                channel_row(channel, &on_air(store, channel, at), at)
            })
            .collect();
        if state.channels.is_empty() {
            rows.push(message_row(NO_CHANNELS));
        }
        window.set_list_rows(ModelRc::new(VecModel::from(rows)));
        state.shown_top = Some(top);
    }
    let focus = state.list.focus() - top;
    window.set_list_focus(i32::try_from(focus).unwrap_or_default());
}

/// The row of the channel playing, with its programmes at `at` (Unix seconds); `None` for an
/// item played on its own.
pub(super) fn playing_row(state: &State, at: i64) -> Option<ChannelRow> {
    let channel = state.channels.get(state.autoplay.channel()?)?;
    let on_air = on_air(state.settings.store(), channel, at);
    Some(channel_row(channel, &on_air, at))
}

/// The time now in Unix seconds.
pub(super) fn unix_now() -> i64 {
    let since = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    i64::try_from(since.as_secs()).unwrap_or_default()
}

/// What the stored guide has on `channel` at `at` (Unix seconds); nothing without a store.
fn on_air(store: Option<&Store>, channel: &Channel, at: i64) -> OnAir {
    (store.and_then(|store| store.on_air(channel, at).ok())).unwrap_or_default()
}

/// The title of the programme on `channel` at `at` (Unix seconds); empty without a store or
/// a programme (D-311).
pub(super) fn now_on(store: Option<&Store>, channel: &Channel, at: i64) -> String {
    (on_air(store, channel, at).now).map_or_else(String::new, |programme| programme.title)
}
