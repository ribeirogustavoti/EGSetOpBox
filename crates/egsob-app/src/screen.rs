// SPDX-License-Identifier: GPL-3.0-only
//! Runs auto-play every 250 ms, handles the keys and shows the screen (Chat Master D-188,
//! D-191, D-250, D-269); the list has the add-ons' channels after the test items (D-288).

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;
use std::time::{Duration, Instant};

use egsob_core::{
    ADDONS_DIR, Action, Channel, LoadedAddons, Playback, PlaybackEvent, Remote, RemoteEvent, Store,
    TEST_MEDIA_PATH, TestItem, load_test_media, log,
};
use slint::{ComponentHandle, Timer, TimerMode, Weak};

use crate::autoplay::{AutoPlay, Report, Screen};
use crate::frames::FrameLog;
use crate::loader::Loader;
use crate::logging::Logging;
use crate::osd::Osd;
use crate::ui::Placeholder;

mod digits;
mod entry_screen;
mod groups;
mod guide;
mod guide_grid;
mod keyboard;
mod keys;
mod list;
mod list_screen;
mod pointer;
mod relist;
mod settings;
mod settings_screen;
mod tick;

use digits::Digits;
use groups::Groups;
use guide::GuideView;
use list::ListFocus;
use pointer::Pointer;
use settings_screen::SettingsScreen;

/// How often the player is polled and the screen updated.
const TICK: Duration = Duration::from_millis(250);

/// Auto-play, the list focus, the settings screen, the loader, the OSD and the frame
/// statistics, shared by the timer and the key callback.
struct State {
    autoplay: AutoPlay,
    /// The test items, for a new channel list.
    tests: Vec<TestItem>,
    /// The channels auto-play plays, in the same order (D-305).
    channels: Vec<Channel>,
    groups: Groups,
    /// A channel number being typed (D-307).
    digits: Digits,
    guide: GuideView,
    guide_grid: Option<guide_grid::GuideGrid>,
    list: ListFocus,
    settings: SettingsScreen,
    /// The first row the list shows, while it shows.
    shown_top: Option<usize>,
    pointer: Pointer,
    loader: Loader,
    osd: Osd,
    frames: FrameLog,
}

/// Starts auto-play of the test list and the add-ons' channels on `playback`, handles the keys of `window` and the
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
    let tests = match load_test_media(Path::new(TEST_MEDIA_PATH)) {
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
    let addons = LoadedAddons::load(Path::new(ADDONS_DIR), store.as_ref().ok());
    let guide = GuideView::start(&addons, store.is_ok());
    let settings = SettingsScreen::new(store, logging, addons);
    let channels = settings.channels(&tests);
    let Some(autoplay) = AutoPlay::new(relist::items(&channels), Instant::now()) else {
        return timer;
    };
    let list = ListFocus::new(autoplay.titles().count() + 1);
    let state = Rc::new(RefCell::new(State {
        autoplay,
        tests,
        channels,
        groups: Groups::default(),
        digits: Digits::default(),
        guide,
        guide_grid: None,
        list,
        settings,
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
    let digit_state = Rc::clone(&state);
    let digit_window = window.as_weak();
    window.on_digit(move |digit| {
        let state = &mut digit_state.borrow_mut();
        let digit = u8::try_from(digit).unwrap_or_default();
        on_key(state, playback, Some(Action::Digit(digit)));
        refresh(&digit_window, state);
    });
    let pointer_state = Rc::clone(&state);
    window.on_pointer_moved(move || pointer_state.borrow_mut().pointer.moved(Instant::now()));
    let hover_state = Rc::clone(&state);
    let hover_window = window.as_weak();
    window.on_list_hover(move |row| {
        let state = &mut hover_state.borrow_mut();
        list_screen::on_hover(state, row);
        refresh(&hover_window, state);
    });
    on_settings_hover(window, &state);
    on_entry_input(window, &state);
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
        if state.settings.act(action) {
            relist::relist(state);
        }
        return;
    }
    if screen == Screen::List && guide_grid::act(state, action, list_screen::unix_now()) {
        return;
    }
    if let (Action::Digit(digit), false) = (action, screen == Screen::Splash) {
        if let Some(number) = state.digits.push(digit, now) {
            list_screen::go_to(state, number, screen == Screen::List, now);
        }
        return;
    }
    if screen == Screen::List {
        list_screen::on_list(state, action);
        return;
    }
    match action {
        Action::ChannelUp => list_screen::zap(state, 1),
        Action::ChannelDown => list_screen::zap(state, -1),
        Action::Back | Action::Stop => {
            state.autoplay.back();
            list_screen::focus_current(state);
        }
        action if screen == Screen::Video => keys::play(playback, action),
        _ => {}
    }
    if screen == Screen::Video {
        state.osd.show(now);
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

/// A USB keyboard types on the text-entry screen, and the mouse over a key focuses it
/// (D-251, D-270).
fn on_entry_input(window: &Placeholder, state: &Rc<RefCell<State>>) {
    let typed_state = Rc::clone(state);
    let typed_window = window.as_weak();
    window.on_typed(move |text| {
        let state = &mut typed_state.borrow_mut();
        state.settings.typed(&text);
        refresh(&typed_window, state);
    });
    let hover_state = Rc::clone(state);
    let hover_window = window.as_weak();
    window.on_entry_key_hover(move |index| {
        let state = &mut hover_state.borrow_mut();
        state.settings.hover_key(index);
        refresh(&hover_window, state);
    });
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
        && let Err(reason) = state.loader.start(autoplay.title(), source, playback)
    {
        autoplay.report(Report::Failed(reason), now);
    }
    if let Err(reason) = state.loader.poll(playback) {
        autoplay.report(Report::Failed(reason), now);
    }
    let screen = autoplay.screen(now);
    if let Some(number) = state.digits.take_due(now) {
        list_screen::go_to(state, number, screen == Screen::List, now);
    }
    window.set_zap_text(state.digits.text(now).into());
    if screen != Screen::Video {
        state.osd.hide();
    }
    show(window, &screen);
    list_screen::show_list(window, state, &screen);
    tick::hide_pointer(window, state, now);
    tick::show_osd(window, state, playback, now);
    tick::log_frames(state, playback, &screen, now);
}

/// Shows the screen and the list at once after a key, so the focus does not wait for the
/// next tick, and the settings screen, which only a key or the mouse changes (D-269).
fn refresh(window: &Weak<Placeholder>, state: &mut State) {
    if let Some(window) = window.upgrade() {
        let screen = state.autoplay.screen(Instant::now());
        show(&window, &screen);
        list_screen::show_list(&window, state, &screen);
        state.settings.show(&window, screen == Screen::List);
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
