// SPDX-License-Identifier: GPL-3.0-only
//! Home on the window (Chat Master D-327): the rows from the home feed and the favourite
//! channels, the keys, and what it shows. Writes `home shown (<rows> rows)` each time Home
//! appears and each time its number of rows changes while it shows.

use std::rc::Rc;

use egsob_core::{Action, HomeFeed, HomeRows, log};
use slint::{Image, Model, ModelRc, SharedString, VecModel};

use super::State;
use super::home::{Entry, HomeFocus, MENU, Picked};
use super::list_screen::{now_on, unix_now};
use crate::autoplay::Screen;
use crate::ui::{HomePoster, HomeRow, HomeView, Placeholder};

/// Shown on Home without a TMDB API key (D-327).
pub(super) const NO_KEY: &str = "Add a TMDB API key in Settings";

/// The title of the row of favourite channels (D-327).
const FAVOURITES: &str = "Favourite channels";

/// Home's state: open or not, its feed, its rows as the window shows them and its focus.
pub(super) struct HomeScreen {
    open: bool,
    feed: HomeFeed,
    no_key: bool,
    /// The rows from the feed, with their posters loaded.
    feed_rows: Vec<HomeRow>,
    /// The favourite channels, by index, and the minute their tiles were made.
    favourites: (Vec<usize>, i64),
    model: Rc<VecModel<HomeRow>>,
    focus: HomeFocus,
    /// The number of rows written to the journal while Home shows.
    logged: Option<usize>,
}

impl HomeScreen {
    /// Home, open, its rows coming from `feed`.
    pub(super) fn new(feed: HomeFeed) -> Self {
        Self {
            open: true,
            feed,
            no_key: false,
            feed_rows: Vec::new(),
            favourites: (Vec::new(), -1),
            model: Rc::new(VecModel::default()),
            focus: HomeFocus::default(),
            logged: None,
        }
    }

    /// Whether Home is open (it shows on the list screen unless the settings are open).
    pub(super) fn is_open(&self) -> bool {
        self.open
    }

    /// Opens Home (Back on the list, D-327).
    pub(super) fn open(&mut self) {
        self.open = true;
    }
}

/// What an action does on Home (D-327): the arrows move the focus, OK picks the focused
/// entry or poster; Back and the other keys do nothing.
pub(super) fn act(state: &mut State, action: Action) {
    let focus = &mut state.home.focus;
    match action {
        Action::Up => focus.down(-1),
        Action::Down => focus.down(1),
        Action::Left => focus.side(-1),
        Action::Right => focus.side(1),
        Action::Ok => match focus.ok() {
            Picked::Entry(Entry::Home) => focus.focus_rows(),
            Picked::Entry(Entry::LiveTv) => state.home.open = false,
            Picked::Entry(Entry::Settings) => state.settings.open(),
            Picked::Entry(Entry::Movies | Entry::Series | Entry::Search) => {}
            Picked::Poster { row, column } => {
                let favourite = (row == state.home.feed_rows.len())
                    .then(|| state.home.favourites.0.get(column).copied())
                    .flatten();
                if let Some(index) = favourite {
                    state.autoplay.play(index);
                }
            }
        },
        _ => {}
    }
}

/// Shows Home when it is open on the list screen and the settings are closed, with the
/// rows the feed sent and the favourite channels.
pub(super) fn show(window: &Placeholder, state: &mut State, screen: &Screen) {
    take_feed(state);
    let visible = *screen == Screen::List && state.home.open && !state.settings.is_open();
    if !visible {
        state.home.logged = None;
        window.set_home(HomeView::default());
        return;
    }
    if state.home.logged.is_none() && state.home.no_key {
        state.home.feed = HomeFeed::start(state.settings.store());
    }
    favourites(state);
    let home = &mut state.home;
    let rows = home.model.row_count();
    if home.logged != Some(rows) {
        log::info(&format!("home shown ({rows} rows)"));
        home.logged = Some(rows);
    }
    for row in 0..rows {
        let first = i32::try_from(home.focus.first(row)).unwrap_or_default();
        if let Some(mut data) = home.model.row_data(row)
            && data.first != first
        {
            data.first = first;
            home.model.set_row_data(row, data);
        }
    }
    let (menu_focus, in_menu) = home.focus.menu();
    let (row, column, top) = home.focus.position();
    let menu: Vec<SharedString> = MENU.iter().map(|entry| entry.name().into()).collect();
    window.set_home(HomeView {
        visible: true,
        menu: ModelRc::new(VecModel::from(menu)),
        menu_focus: index(menu_focus),
        in_menu,
        rows: ModelRc::from(Rc::clone(&home.model)),
        top: index(top),
        row: index(row),
        column: index(column),
        message: if home.no_key { NO_KEY } else { "" }.into(),
    });
}

/// Takes the rows the feed sent, loading their posters.
fn take_feed(state: &mut State) {
    let Some(rows) = state.home.feed.take() else {
        return;
    };
    let home = &mut state.home;
    home.no_key = rows == HomeRows::NoKey;
    home.feed_rows = match rows {
        HomeRows::NoKey => Vec::new(),
        HomeRows::Rows(rows) => rows.iter().filter_map(feed_row).collect(),
    };
    home.favourites.1 = -1;
}

/// A feed row as the window shows it; `None` when it has no title.
fn feed_row(row: &egsob_core::HomeRow) -> Option<HomeRow> {
    let posters: Vec<HomePoster> = (row.posters.iter())
        .map(|poster| {
            let image = (poster.image.as_deref()).and_then(|path| Image::load_from_path(path).ok());
            HomePoster {
                title: poster.title.as_str().into(),
                subtitle: SharedString::new(),
                has_image: image.is_some(),
                image: image.unwrap_or_default(),
            }
        })
        .collect();
    (!posters.is_empty()).then(|| HomeRow {
        title: row.title.as_str().into(),
        posters: ModelRc::new(VecModel::from(posters)),
        first: 0,
    })
}

/// Makes the rows again when the favourite channels, the feed's rows or the minute changed:
/// the feed's rows, then the favourite channels with the programme now on.
fn favourites(state: &mut State) {
    let channels: Vec<usize> = (state.channels.iter().enumerate())
        .filter(|(_, channel)| channel.favourite)
        .map(|(index, _)| index)
        .collect();
    let now = unix_now();
    if state.home.favourites == (channels.clone(), now / 60) {
        return;
    }
    let tiles: Vec<HomePoster> = (channels.iter())
        .map(|index| {
            let channel = &state.channels[*index];
            HomePoster {
                title: format!("{}  {}", channel.number, channel.name).into(),
                subtitle: now_on(state.settings.store(), channel, now).into(),
                image: Image::default(),
                has_image: false,
            }
        })
        .collect();
    let home = &mut state.home;
    let mut rows = home.feed_rows.clone();
    if !tiles.is_empty() {
        rows.push(HomeRow {
            title: FAVOURITES.into(),
            posters: ModelRc::new(VecModel::from(tiles)),
            first: 0,
        });
    }
    home.focus
        .set_rows(rows.iter().map(|row| row.posters.row_count()).collect());
    home.model.set_vec(rows);
    home.favourites = (channels, now / 60);
}

/// `value` for the window.
fn index(value: usize) -> i32 {
    i32::try_from(value).unwrap_or_default()
}
