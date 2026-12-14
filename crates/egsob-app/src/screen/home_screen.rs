// SPDX-License-Identifier: GPL-3.0-only
//! Home on the window (Chat Master D-327, D-342): the rows from the home feed and the
//! favourite channels, or the Movies or Series grid, and a title's details over them; the
//! keys, and what it shows. Writes
//! `home shown (<rows> rows)` each time Home appears and each time its number of rows
//! changes while it shows.

use std::rc::Rc;

use egsob_core::{Action, Answer, CatalogQueries, HomeFeed, HomeRows, MediaKind, Poster, log};
use slint::{Model, ModelRc, SharedString, VecModel};

use super::State;
use super::details::{DetailsState, Outcome};
use super::home::{Entry, Grid, HomeFocus, MENU, Picked};
use super::home_rows::{Images, details_view, favourites_row, index, poster_row};
use super::list_screen::unix_now;
use crate::autoplay::Screen;
use crate::ui::{DetailsView, HomeRow, HomeView, Placeholder};

/// Shown on Home without a TMDB API key (D-327).
pub(super) const NO_KEY: &str = "Add a TMDB API key in Settings";

/// Shown on a grid when TMDB did not answer (D-342).
const FAILED: &str = "Could not load from TMDB";

/// Home's state: open or not, its feed, its rows as the window shows them and its focus.
pub(super) struct HomeScreen {
    open: bool,
    feed: HomeFeed,
    queries: CatalogQueries,
    /// The Movies or Series grid shown instead of Home's rows, and its message.
    grid: Option<(Grid, &'static str)>,
    /// The focus goes to the rows once they come.
    to_rows: bool,
    no_key: bool,
    /// The rows from the feed, with their posters loaded, and their titles.
    feed_rows: Vec<HomeRow>,
    feed_posters: Vec<Vec<Poster>>,
    /// The title's details shown over Home.
    details: Option<DetailsState>,
    /// The favourite channels, by index, and the minute the rows were made (-1: make them
    /// again).
    favourites: (Vec<usize>, i64),
    model: Rc<VecModel<HomeRow>>,
    focus: HomeFocus,
    /// The number of rows written to the journal while Home shows.
    logged: Option<usize>,
    images: Images,
}

impl HomeScreen {
    /// Home, open, its rows coming from `feed` and its grids from `queries`.
    pub(super) fn new(feed: HomeFeed, queries: CatalogQueries) -> Self {
        Self {
            open: true,
            feed,
            queries,
            grid: None,
            to_rows: false,
            no_key: false,
            feed_rows: Vec::new(),
            feed_posters: Vec::new(),
            details: None,
            favourites: (Vec::new(), -1),
            model: Rc::new(VecModel::default()),
            focus: HomeFocus::default(),
            logged: None,
            images: Images::default(),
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

/// What an action does on Home (D-327, D-342): the arrows move the focus (a grid asks its
/// next page on its last line), OK picks the focused entry or poster, Back on a grid returns
/// to Home; the other keys do nothing.
pub(super) fn act(state: &mut State, action: Action) {
    let home = &mut state.home;
    if let Some(details) = &mut home.details {
        match details.act(action) {
            Outcome::Close => home.details = None,
            Outcome::Ask(query) => home.queries.ask(query),
            Outcome::Stay => {}
        }
        return;
    }
    match action {
        Action::Up => home.focus.down(-1),
        Action::Down => home.focus.down(1),
        Action::Left => home.focus.side(-1),
        Action::Right => home.focus.side(1),
        Action::Ok => ok(state),
        Action::Back if home.grid.take().is_some() => {
            home.focus.focus_menu(Entry::Home);
            home.favourites.1 = -1;
        }
        _ => {}
    }
    let home = &mut state.home;
    let (line, _, _) = home.focus.position();
    if let Some(query) = (home.grid.as_mut()).and_then(|(grid, _)| grid.next(line)) {
        home.queries.ask(query);
    }
}

/// What OK does on the focused menu entry or poster.
fn ok(state: &mut State) {
    let home = &mut state.home;
    match home.focus.ok() {
        Picked::Entry(Entry::Home) => {
            if home.grid.take().is_some() {
                home.favourites.1 = -1;
            }
            home.focus.focus_rows();
        }
        Picked::Entry(Entry::LiveTv) => home.open = false,
        Picked::Entry(Entry::Settings) => state.settings.open(),
        Picked::Entry(Entry::Movies) => open_grid(home, MediaKind::Movie),
        Picked::Entry(Entry::Series) => open_grid(home, MediaKind::Series),
        Picked::Entry(Entry::Search) => {}
        Picked::Poster { row, column } => {
            if let Some(poster) = poster(home, row, column) {
                let (details, query) = DetailsState::new(&poster);
                home.queries.ask(query);
                home.details = Some(details);
                return;
            }
            let favourite = (home.grid.is_none() && row == home.feed_rows.len())
                .then(|| home.favourites.0.get(column).copied())
                .flatten();
            if let Some(index) = favourite {
                state.autoplay.play(index);
            }
        }
    }
}

/// The title at `column` of row `row`: on the grid, or on a feed row; `None` on the
/// favourite channels.
fn poster(home: &HomeScreen, row: usize, column: usize) -> Option<Poster> {
    match &home.grid {
        Some((grid, _)) => grid.lines().get(row)?.get(column).cloned(),
        None => home.feed_posters.get(row)?.get(column).cloned(),
    }
}

/// Shows the grid of `kind`, asking its first page.
fn open_grid(home: &mut HomeScreen, kind: MediaKind) {
    let (grid, query) = Grid::new(kind);
    home.queries.ask(query);
    home.grid = Some((grid, ""));
    home.favourites.1 = -1;
}

/// Shows Home when it is open on the list screen and the settings are closed, with the
/// rows the feed sent and the favourite channels.
pub(super) fn show(window: &Placeholder, state: &mut State, screen: &Screen) {
    take_feed(state);
    take_answers(&mut state.home);
    let visible = *screen == Screen::List && state.home.open && !state.settings.is_open();
    if !visible {
        state.home.logged = None;
        window.set_home(HomeView::default());
        return;
    }
    if state.home.logged.is_none() && state.home.no_key {
        state.home.feed = HomeFeed::start(state.settings.store());
        state.home.queries = CatalogQueries::start(state.settings.store());
    }
    rows(state);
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
        message: match &home.grid {
            Some((_, message)) => message,
            None if home.no_key => NO_KEY,
            None => "",
        }
        .into(),
        details: (home.details.as_ref()).map_or_else(DetailsView::default, |details| {
            details_view(details, &mut home.images)
        }),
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
        HomeRows::Rows(rows) => {
            home.feed_posters = (rows.iter())
                .filter(|row| !row.posters.is_empty())
                .map(|row| row.posters.clone())
                .collect();
            (rows.iter())
                .filter_map(|row| poster_row(&row.title, &row.posters, &mut home.images))
                .collect()
        }
    };
    home.favourites.1 = -1;
}

/// Takes the catalog's answers: the details shown, their episodes, the grid's pages, or
/// why they did not come.
fn take_answers(home: &mut HomeScreen) {
    while let Some(answer) = home.queries.take() {
        if let Some(details) = &mut home.details {
            match &answer {
                Answer::Details(info) => {
                    if let Some(query) = details.take_details((**info).clone()) {
                        home.queries.ask(query);
                    }
                }
                Answer::Season {
                    id,
                    number,
                    episodes,
                } => {
                    details.take_season(*id, *number, episodes.clone());
                }
                Answer::NoKey => details.set_message(NO_KEY),
                Answer::Failed(_) => details.set_message(FAILED),
                _ => {}
            }
        }
        let Some((grid, message)) = &mut home.grid else {
            continue;
        };
        match answer {
            Answer::Page {
                kind,
                page,
                total_pages,
                posters,
            } if kind == grid.kind() => {
                home.to_rows |= grid.take(page, total_pages, posters);
                home.favourites.1 = -1;
            }
            Answer::NoKey => *message = NO_KEY,
            Answer::Failed(_) => *message = FAILED,
            _ => {}
        }
    }
}

/// Makes the rows again when they changed: the grid's lines, or the feed's rows then the
/// favourite channels with the programme now on (also each minute).
fn rows(state: &mut State) {
    let channels: Vec<usize> = (state.channels.iter().enumerate())
        .filter(|(_, channel)| channel.favourite)
        .map(|(index, _)| index)
        .collect();
    let now = unix_now();
    let key = (channels, now / 60);
    let home = &state.home;
    if home.favourites == key {
        return;
    }
    let tiles = favourites_row(&state.channels, &key.0, state.settings.store(), now);
    let home = &mut state.home;
    let rows: Vec<HomeRow> = match &home.grid {
        Some((grid, _)) => (grid.lines().iter())
            .filter_map(|line| poster_row("", line, &mut home.images))
            .collect(),
        None => home.feed_rows.iter().cloned().chain(tiles).collect(),
    };
    home.focus
        .set_rows(rows.iter().map(|row| row.posters.row_count()).collect());
    if std::mem::take(&mut home.to_rows) {
        home.focus.focus_rows();
    }
    home.model.set_vec(rows);
    home.favourites = key;
}
