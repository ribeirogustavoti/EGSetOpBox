// SPDX-License-Identifier: GPL-3.0-only
//! Runs auto-play every 250 ms, handles the keys and shows the screen (Chat Master D-188,
//! D-191, D-250, D-269).

use std::cell::RefCell;
use std::iter;
use std::path::Path;
use std::rc::Rc;
use std::time::{Duration, Instant};

use egsob_core::{
    Action, Playback, PlaybackEvent, Remote, RemoteEvent, Store, TEST_MEDIA_PATH, load_test_media,
    log,
};
use slint::platform::WindowEvent;
use slint::{ComponentHandle, ModelRc, SharedString, Timer, TimerMode, VecModel, Weak};

use crate::autoplay::{AutoPlay, Report, Screen};
use crate::frames::FrameLog;
use crate::loader::Loader;
use crate::logging::Logging;
use crate::osd::{self, Osd};
use crate::ui::Placeholder;

mod keys;
mod list;
mod pointer;
mod settings;
mod settings_screen;

use list::{ListFocus, ROWS};
use pointer::Pointer;
use settings_screen::{SETTINGS_TITLE, SettingsScreen};

/// How often the player is polled and the screen updated.
const TICK: Duration = Duration::from_millis(250);

/// Auto-play, the list focus, the settings screen, the loader, the OSD and the frame
/// statistics, shared by the timer and the key callback.
struct State {
    autoplay: AutoPlay,
    list: ListFocus,
    settings: SettingsScreen,
    /// The first row the list shows, while it shows.
    shown_top: Option<usize>,
    pointer: Pointer,
    loader: Loader,
    osd: Osd,
    frames: FrameLog,
}

/// Starts auto-play of the test list on `playback`, handles the keys of `window` and the
/// events of `remote`, and shows its screens there; the settings screen shows `store` (or
/// why it did not open) and `logging`'s level.
///
/// Keep the returned timer alive as long as the UI runs. If the test list cannot be read,
/// the error screen stays with the reason, nothing plays and the remote is dropped.
pub fn start(
    window: &Placeholder,
    playback: Playback,
    remote: Remote,
    store: Result<Store, String>,
    logging: Logging,
) -> Timer {
    let timer = Timer::default();
    let items = match load_test_media(Path::new(TEST_MEDIA_PATH)) {
        Ok(items) => items,
        Err(error) => {
            log::error(&format!("test list {TEST_MEDIA_PATH}: {error}"));
            let reason = error.to_string();
            show(
                window,
                &Screen::Error {
                    title: "Test list".to_owned(),
                    reason,
                },
            );
            return timer;
        }
    };
    let Some(autoplay) = AutoPlay::new(items, Instant::now()) else {
        return timer;
    };
    let list = ListFocus::new(autoplay.titles().count() + 1);
    let state = Rc::new(RefCell::new(State {
        autoplay,
        list,
        settings: SettingsScreen::new(store, logging),
        shown_top: None,
        pointer: Pointer::default(),
        loader: Loader::default(),
        osd: Osd::default(),
        frames: FrameLog::default(),
    }));
    let key_state = Rc::clone(&state);
    let key_window = window.as_weak();
    window.on_action(move |key| {
        let state = &mut key_state.borrow_mut();
        on_key(state, playback, keys::action(key));
        refresh(&key_window, state);
    });
    let remote_state = Rc::clone(&state);
    let remote_window = window.as_weak();
    window.on_remote(move || {
        let state = &mut remote_state.borrow_mut();
        while let Some(event) = remote.try_next() {
            on_remote(state, playback, event);
        }
        refresh(&remote_window, state);
    });
    let pointer_state = Rc::clone(&state);
    window.on_pointer_moved(move || pointer_state.borrow_mut().pointer.moved(Instant::now()));
    let hover_state = Rc::clone(&state);
    let hover_window = window.as_weak();
    window.on_list_hover(move |row| {
        let state = &mut hover_state.borrow_mut();
        on_hover(state, row);
        refresh(&hover_window, state);
    });
    on_settings_hover(window, &state);
    let weak = window.as_weak();
    timer.start(TimerMode::Repeated, TICK, move || {
        if let Some(window) = weak.upgrade() {
            step(&mut state.borrow_mut(), playback, &window);
        }
    });
    timer
}

/// What a remote event does: an action as a key (D-248); TV standby pauses the player
/// (D-249).
fn on_remote(state: &mut State, playback: Playback, event: RemoteEvent) {
    match event {
        RemoteEvent::Action(action) => on_key(state, playback, Some(action)),
        RemoteEvent::Standby => keys::set_pause(playback, true),
    }
}

/// What a key or remote action does (Chat Master D-248, D-250): on the list, the focus moves
/// and OK plays; elsewhere channel up/down move on and Back or Stop return to the list; the
/// player actions only on the video, where any key shows the OSD. No key acts on the start
/// splash. `None` is a key without an action.
fn on_key(state: &mut State, playback: Playback, action: Option<Action>) {
    let now = Instant::now();
    let screen = state.autoplay.screen(now);
    let Some(action) = action else {
        return;
    };
    if screen == Screen::List && state.settings.is_open() {
        state.settings.act(action);
        return;
    }
    if screen == Screen::List {
        on_list(state, action);
        return;
    }
    match action {
        Action::ChannelUp => state.autoplay.next(),
        Action::ChannelDown => state.autoplay.previous(),
        Action::Back | Action::Stop => {
            state.autoplay.back();
            state.list.set(state.autoplay.index());
        }
        action if screen == Screen::Video => keys::play(playback, action),
        _ => {}
    }
    if screen == Screen::Video {
        state.osd.show(now);
    }
}

/// The mouse over row `row` of the visible titles focuses that item, on the list (D-251).
fn on_hover(state: &mut State, row: i32) {
    if state.autoplay.screen(Instant::now()) == Screen::List
        && !state.settings.is_open()
        && let Ok(row) = usize::try_from(row)
    {
        state.list.set(state.list.top() + row);
    }
}

/// The mouse over a category or a row of the settings screen focuses it (D-251, D-269).
fn on_settings_hover(window: &Placeholder, state: &Rc<RefCell<State>>) {
    let category_state = Rc::clone(state);
    let category_window = window.as_weak();
    window.on_settings_category_hover(move |index| {
        let state = &mut category_state.borrow_mut();
        state.settings.hover_category(index);
        refresh(&category_window, state);
    });
    let row_state = Rc::clone(state);
    let row_window = window.as_weak();
    window.on_settings_row_hover(move |row| {
        let state = &mut row_state.borrow_mut();
        state.settings.hover_row(row);
        refresh(&row_window, state);
    });
}

/// What an action does on the list (D-250): Up/Down move the focus by one row, channel
/// up/down by one screen, OK plays the focused item or, on the last row, opens the settings
/// screen (D-269).
fn on_list(state: &mut State, action: Action) {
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

/// One tick: passes the player's events on, stops a failed item, starts the next item when
/// due (after an error), loads a resolved live stream, shows the screen and the OSD, and
/// writes the frame statistics.
fn step(state: &mut State, playback: Playback, window: &Placeholder) {
    let now = Instant::now();
    let autoplay = &mut state.autoplay;
    while let Some(event) = playback.next_event() {
        let report = report(event);
        if report == Report::Started {
            log::info(&playing_line(autoplay.title()));
        }
        autoplay.report(report, now);
    }
    if autoplay.take_stop() {
        state.loader = Loader::default();
        if let Err(error) = playback.stop() {
            log::warn(&format!("stop: {error}"));
        }
    }
    autoplay.tick(now);
    if let Some(source) = autoplay.take_load()
        && let Err(reason) = state.loader.start(source, playback)
    {
        autoplay.report(Report::Failed(reason), now);
    }
    if let Err(reason) = state.loader.poll(playback) {
        autoplay.report(Report::Failed(reason), now);
    }
    let screen = autoplay.screen(now);
    if screen != Screen::Video {
        state.osd.hide();
    }
    show(window, &screen);
    show_list(window, state, &screen);
    hide_pointer(window, state, now);
    show_osd(window, state, playback, now);
    log_frames(state, playback, &screen, now);
}

/// Writes the frame-statistics lines (D-204) to stderr (journald).
fn log_frames(state: &mut State, playback: Playback, screen: &Screen, now: Instant) {
    let showing = (*screen == Screen::Video).then(|| state.autoplay.title());
    let reading = showing.and_then(|_| playback.frame_stats());
    for line in state.frames.tick(now, showing, reading) {
        log::info(&line);
    }
}

/// Hides the mouse pointer 3 s after it last moved (D-251): the window is told the pointer
/// left, so the renderer stops drawing it until it moves again.
fn hide_pointer(window: &Placeholder, state: &mut State, now: Instant) {
    if state.pointer.take_hide(now) {
        window.window().dispatch_event(WindowEvent::PointerExited);
    }
}

/// Shows the screen and the list at once after a key, so the focus does not wait for the
/// next tick, and the settings screen, which only a key or the mouse changes (D-269).
fn refresh(window: &Weak<Placeholder>, state: &mut State) {
    if let Some(window) = window.upgrade() {
        let screen = state.autoplay.screen(Instant::now());
        show(&window, &screen);
        show_list(&window, state, &screen);
        state.settings.show(&window, screen == Screen::List);
    }
}

/// Shows the list's visible titles, the last one `Settings`, and the focus (D-250, D-257,
/// D-269); the titles are set again only when the list scrolls. Writes `list shown` (D-252)
/// each time the list appears.
fn show_list(window: &Placeholder, state: &mut State, screen: &Screen) {
    window.set_list_visible(*screen == Screen::List && !state.settings.is_open());
    if *screen != Screen::List || state.settings.is_open() {
        state.shown_top = None;
        return;
    }
    let top = state.list.top();
    if state.shown_top.is_none() {
        log::info("list shown");
    }
    if state.shown_top != Some(top) {
        let titles = state.autoplay.titles().chain(iter::once(SETTINGS_TITLE));
        let titles: Vec<SharedString> = (titles.skip(top).take(ROWS))
            .map(SharedString::from)
            .collect();
        window.set_list_titles(ModelRc::new(VecModel::from(titles)));
        state.shown_top = Some(top);
    }
    let focus = state.list.focus() - top;
    window.set_list_focus(i32::try_from(focus).unwrap_or_default());
}

/// Sets the OSD and pause-icon properties (D-192); they only show over the video. A live
/// stream shows LIVE even when mpv gives it a duration (D-239).
fn show_osd(window: &Placeholder, state: &State, playback: Playback, now: Instant) {
    let visible = state.osd.is_visible(now);
    let paused = playback.is_paused().unwrap_or(false);
    window.set_osd_visible(visible);
    window.set_pause_icon_visible(paused && !visible);
    if visible {
        let duration = playback.duration().filter(|_| !playback.is_live());
        let content = osd::content(playback.position(), duration);
        window.set_osd_title(state.autoplay.title().into());
        window.set_osd_live(content.live);
        window.set_osd_paused(paused);
        window.set_osd_progress(content.progress);
        window.set_osd_time(content.time_text.into());
    }
}

/// The journal line for an item that starts playing (Chat Master D-236).
fn playing_line(title: &str) -> String {
    format!("playing: {title}")
}

/// Turns core's event into auto-play's report; failures also go to stderr (journald).
fn report(event: PlaybackEvent) -> Report {
    match event {
        PlaybackEvent::Started => Report::Started,
        PlaybackEvent::Ended => Report::Ended,
        PlaybackEvent::Failed(error) => {
            log::warn(&format!("playback failed: {error}"));
            Report::Failed(error.to_string())
        }
    }
}

/// Sets the window's properties for `screen`.
fn show(window: &Placeholder, screen: &Screen) {
    let (video, title, reason) = match screen {
        Screen::Splash | Screen::List => (false, "", ""),
        Screen::Video => (true, "", ""),
        Screen::Error { title, reason } => (false, title.as_str(), reason.as_str()),
    };
    window.set_video_visible(video);
    window.set_error_title(title.into());
    window.set_error_reason(reason.into());
}

#[cfg(test)]
mod tests;
