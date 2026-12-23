// SPDX-License-Identifier: GPL-3.0-only
//! Runs auto-play every 250 ms, handles the keys and shows the screen (Chat Master D-188,
//! D-191, D-250, D-269, D-327): Home first, the sidebar's other sections (M11), and the
//! list of the add-ons' channels.

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;
use std::time::{Duration, Instant};

use egsob_core::{
    ADDONS_DIR, Action, CatalogQueries, Channel, HomeFeed, LoadedAddons, Playback, PlaybackEvent,
    Remote, RemoteEvent, Store, UPDATES_DIR, log,
};
use slint::{ComponentHandle, Timer, TimerMode, Weak};

use crate::autoplay::{AutoPlay, Report, Screen};
use crate::frames::FrameLog;
use crate::loader::{self, Loader};
use crate::logging::Logging;
use crate::osd::Osd;
use crate::ui::Placeholder;

mod callbacks;
mod details;
mod digits;
mod entry_screen;
mod failure;
mod frame;
mod groups;
mod guide;
mod guide_grid;
mod home;
mod home_rows;
mod home_screen;
mod keyboard;
mod keys;
mod licence;
mod list;
mod list_screen;
mod options_menu;
mod overlay;
mod pointer;
mod previous;
mod relist;
mod reload;
mod sections;
mod settings;
mod settings_screen;
mod shown;
mod sidebar;
mod splash;
mod tick;
mod tile;
mod watching;

use digits::Digits;
use groups::Groups;
use guide::GuideView;
use home_screen::HomeScreen;
use list::ListFocus;
use pointer::Pointer;
use reload::Reload;
use settings_screen::SettingsScreen;
use sidebar::Sidebar;
use watching::Watching;

/// How often the player is polled and the screen updated.
const TICK: Duration = Duration::from_millis(250);

/// Auto-play, the list focus, the settings screen, the loader, the OSD and the frame
/// statistics, shared by the timer and the key callback.
struct State {
    autoplay: AutoPlay,
    /// The channels auto-play plays, in the same order (D-305).
    channels: Vec<Channel>,
    groups: Groups,
    /// A channel number being typed (D-307).
    digits: Digits,
    guide: GuideView,
    guide_grid: Option<guide_grid::GuideGrid>,
    home: HomeScreen,
    list: ListFocus,
    settings: SettingsScreen,
    /// The sidebar's focus off Home, and what the frame shows (M11).
    sidebar: Sidebar,
    frame_shown: Option<frame::Shown>,
    /// The first row the list shows, while it shows.
    shown_top: Option<usize>,
    pointer: Pointer,
    /// The movie or episode of a stream played on its own (D-335).
    watching: Option<Watching>,
    /// Google's licence, asked before a protected channel plays (D-356).
    licence: Option<licence::Licence>,
    loader: Loader,
    /// The add-ons loaded again after an update (D-371).
    reload: Reload,
    osd: Osd,
    frames: FrameLog,
    /// What the journal last said the screen shows (D-436).
    shown: Option<&'static str>,
    zapped: previous::Zapped,
    /// Whether the video shows in the guide's picture (D-438).
    in_corner: bool,
    /// The options over the video, while they show (D-429).
    options: Option<options_menu::Open>,
}

/// Starts auto-play of the add-ons' channels on `playback`, handles the keys of `window` and the
/// events of `remote`, and shows its screens there; the settings screen shows `store` (or
/// why it did not open) and `logging`'s level.
///
/// Keep the returned timer alive as long as the UI runs.
pub fn start(
    window: &Placeholder,
    playback: Playback,
    remote: Remote,
    store: Result<Store, String>,
    logging: Logging,
) -> Timer {
    let timer = Timer::default();
    let updates = Some(Path::new(UPDATES_DIR));
    let addons = LoadedAddons::load_updated(Path::new(ADDONS_DIR), updates, store.as_ref().ok());
    let guide = GuideView::start(&addons, store.is_ok());
    let home = HomeScreen::new(
        HomeFeed::start(store.as_ref().ok()),
        CatalogQueries::start(store.as_ref().ok()),
    );
    let settings = SettingsScreen::new(store, logging, addons);
    let channels = settings.channels();
    let autoplay = AutoPlay::new(relist::items(&channels), Instant::now());
    let list = ListFocus::new(autoplay.titles().count(), list_screen::ROWS);
    let state = Rc::new(RefCell::new(State {
        autoplay,
        channels,
        groups: Groups::default(),
        digits: Digits::default(),
        guide,
        guide_grid: None,
        home,
        list,
        settings,
        sidebar: Sidebar::default(),
        frame_shown: None,
        shown_top: None,
        pointer: Pointer::default(),
        watching: None,
        licence: None,
        loader: Loader::default(),
        reload: Reload::default(),
        osd: Osd::default(),
        frames: FrameLog::default(),
        shown: None,
        zapped: previous::Zapped::default(),
        in_corner: false,
        options: None,
    }));
    callbacks::connect(window, &state, playback, remote);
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

/// What a key or remote action does (Chat Master D-248, D-250, D-327): on the sidebar
/// (M11), Home and the list, the focus moves and OK picks; elsewhere channel up/down move on,
/// Previous channel goes back to the one before (D-437) and Back or Stop return to Home or
/// the list; the player actions only on the video, where
/// any key shows the OSD. No key acts on the start splash. `None` is a key without an
/// action.
fn on_key(state: &mut State, playback: Playback, action: Option<Action>) {
    let now = Instant::now();
    let screen = state.autoplay.screen(now);
    let Some(action) = action.and_then(|action| licence::act(&mut state.licence, action)) else {
        return;
    };
    if previous::ignores(state, &screen, action) {
        return;
    }
    let (on_list, on_video) = (screen == Screen::List, screen == Screen::Video);
    if options_menu::act(state, playback, action, on_video) {
        return;
    }
    if (on_list || on_video) && guide_grid::act(state, action, list_screen::unix_now(), on_video) {
        return;
    }
    if screen == Screen::List && sections::on_sections(state, action) {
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
        Action::PreviousChannel => previous::go_back(state, now),
        Action::Back | Action::Stop => {
            state.sidebar.clear();
            watching::stop(state, playback);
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

/// One tick: passes the player's events on (a protected channel that stopped is opened again,
/// D-409), stops a failed item and writes why it failed
/// (D-399), starts the next item when due (after an error), loads a resolved live stream,
/// shows the screen and the OSD, and writes the frame statistics.
fn step(state: &mut State, playback: Playback, window: &Placeholder) {
    let now = Instant::now();
    while let Some(event) = playback.next_event() {
        let report = report(event);
        if report == Report::Started {
            log::info(&playing_line(state.autoplay.title(), &state.loader.took()));
        }
        watching::report(state, playback, &report);
        state.autoplay.report(report, now);
    }
    let autoplay = &mut state.autoplay;
    failure::log_reopening(autoplay);
    if autoplay.take_stop() {
        failure::log_failure(&autoplay.screen(now));
        state.loader = Loader::default();
        if let Err(error) = playback.stop() {
            log::warn(&format!("stop: {error}"));
        }
    }
    autoplay.tick(now);
    load_next(state, playback, now);
    licence::tick(state, playback, now);
    if let Err(reason) = state.loader.poll(playback) {
        state.autoplay.report(Report::Failed(reason), now);
    }
    let screen = state.autoplay.screen(now);
    if let Some(number) = state.digits.take_due(now) {
        list_screen::go_to(state, number, screen == Screen::List, now);
    }
    window.set_zap_text(state.digits.text(now).into());
    if screen != Screen::Video {
        state.osd.hide();
    }
    show(window, &screen);
    let shown = shown::name(state, &screen);
    shown::log(&mut state.shown, shown);
    splash::show(window, &state.autoplay);
    licence::show(window, state);
    home_screen::show(window, state, &screen);
    let on_video = screen == Screen::Video;
    guide_grid::show(window, state, screen == Screen::List || on_video);
    guide_grid::place_video(window, state, playback, on_video);
    list_screen::show_list(window, state, &screen);
    frame::show(window, state, &screen);
    if state.settings.poll_stremio() {
        state.settings.show(window, screen == Screen::List);
    }
    watching::tick(state, playback, screen == Screen::Video, now);
    let covered = state.settings.is_open() || state.guide_grid.is_some();
    let idle = screen != Screen::Video && state.watching.is_none() && !covered;
    reload::tick(state, idle, now);
    tick::hide_pointer(window, state, now);
    overlay::show(window, state, playback, now);
    options_menu::tick(window, state, playback, on_video);
    tick::log_frames(state, playback, &screen, now);
}

/// Starts the item auto-play asks for, once Google's licence was asked when it needs it
/// (D-356), writing the channel picked (D-436).
fn load_next(state: &mut State, playback: Playback, now: Instant) {
    let Some(source) = state.autoplay.take_load() else {
        return;
    };
    let channel = state.autoplay.channel();
    let channel = channel.and_then(|index| state.channels.get(index));
    loader::log_zap(channel);
    if let Some(channel) = channel {
        state.zapped.played(channel.number);
    }
    if let Some(source) = licence::ask_first(state, playback, source)
        && let Err(reason) = (state.loader).start(state.autoplay.title(), source, playback)
    {
        state.autoplay.report(Report::Failed(reason), now);
    }
}

/// Shows the screen and the list at once after a key, so the focus does not wait for the
/// next tick, and the settings screen, which only a key or the mouse changes (D-269).
fn refresh(window: &Weak<Placeholder>, state: &mut State) {
    if let Some(window) = window.upgrade() {
        let screen = state.autoplay.screen(Instant::now());
        show(&window, &screen);
        splash::show(&window, &state.autoplay);
        licence::show(&window, state);
        home_screen::show(&window, state, &screen);
        let shown = matches!(screen, Screen::List | Screen::Video);
        guide_grid::show(&window, state, shown);
        list_screen::show_list(&window, state, &screen);
        frame::show(&window, state, &screen);
        state.settings.show(&window, screen == Screen::List);
        options_menu::show(&window, state);
    }
}

/// The journal line for an item that starts playing (Chat Master D-236), with how long it
/// took since it was started (D-436).
fn playing_line(title: &str, took: &str) -> String {
    format!("playing: {title} {took}").trim_end().to_owned()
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
