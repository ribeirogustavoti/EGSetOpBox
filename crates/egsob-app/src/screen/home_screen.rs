// SPDX-License-Identifier: GPL-3.0-only
//! Home on the window (Chat Master D-327, D-342): the rows from the home feed and the
//! favourite channels, or the Movies or Series grid, and a title's details over them; the
//! keys, and what it shows. Writes
//! `home shown (<rows> rows)` each time Home appears and each time its number of rows
//! changes while it shows.

use std::rc::Rc;
use std::time::Instant;

use egsob_core::{
    Action, CatalogQueries, HomeFeed, MediaKind, Poster, Query, ScriptCatalogs, Store, log,
};
use slint::{Model, ModelRc, VecModel};

use super::details::{DetailsState, Outcome, Play};
use super::entry_screen::EntryScreen;
use super::home::{Grid, HomeFocus, Page, Picked};
use super::home_rows::{Images, banner_view, details_view, index};
use super::sidebar::{Entry, MENU};
use super::watching::Watching;
use super::{State, sections};
use crate::autoplay::Screen;
use crate::ui::{BannerView, DetailsView, HomeRow, HomeView, Placeholder};

mod banner;
mod entry;
mod updates;

pub(super) use entry::{hover_key, typed};

use banner::Banner;
use updates::{rows, take_answers, take_feed};

/// Shown on Home without a TMDB API key (D-327).
pub(super) const NO_KEY: &str = "Add a TMDB API key in Settings";

/// Shown on a grid when TMDB did not answer (D-342).
const FAILED: &str = "Could not load from TMDB";

/// When the rows take the focus (D-504).
#[derive(Clone, Copy, PartialEq, Eq)]
enum ToRows {
    /// Never: the focus stays where it is.
    No,
    /// When the grid's first page comes: the section was opened, not only shown from the
    /// menu (D-492).
    FirstPage,
    /// When the rows are made next.
    Next,
}

/// Home's state: open or not, its feed, its rows as the window shows them and its focus.
pub(super) struct HomeScreen {
    open: bool,
    feed: HomeFeed,
    queries: CatalogQueries,
    /// The add-ons with catalogs that were on at start (Chat Master D-470).
    scripts: ScriptCatalogs,
    /// The grid or search results shown instead of Home's rows, and its message.
    page: Option<(Page, &'static str)>,
    /// When the focus goes to the rows (D-504).
    to_rows: ToRows,
    no_key: bool,
    /// The rows from the feed, with their posters loaded, and their titles.
    feed_rows: Vec<HomeRow>,
    feed_posters: Vec<Vec<Poster>>,
    /// The banner over the rows (M11).
    banner: Option<Banner>,
    /// The title's details shown over Home.
    details: Option<DetailsState>,
    /// The text-entry screen over Home (Search).
    entry: Option<EntryScreen>,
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
    /// Home, open, its rows and grids coming from TMDB, the Stremio add-ons in `store` and
    /// the catalogs of `scripts`.
    pub(super) fn new(store: Option<&Store>, scripts: ScriptCatalogs) -> Self {
        Self {
            open: true,
            feed: HomeFeed::start_with(store, scripts.clone()),
            queries: CatalogQueries::start_with(store, scripts.clone()),
            scripts,
            page: None,
            to_rows: ToRows::No,
            no_key: false,
            feed_rows: Vec::new(),
            feed_posters: Vec::new(),
            banner: None,
            details: None,
            entry: None,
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

    /// Whether Search's text-entry screen is open over Home.
    pub(super) fn is_typing(&self) -> bool {
        self.open && self.entry.is_some()
    }

    /// Whether a title's details show over Home.
    pub(super) fn shows_details(&self) -> bool {
        self.details.is_some()
    }

    /// Closes Home (Live TV from the menu).
    pub(super) fn close(&mut self) {
        self.open = false;
    }

    /// Opens Home on `entry`'s section (M11): Home's rows with the focus on them, the
    /// Movies or Series grid (asking its first page) or Search's text entry, the menu's
    /// focus on the other three (D-327, D-342).
    pub(super) fn show_section(&mut self, entry: Entry) {
        self.open = true;
        self.to_rows = ToRows::FirstPage;
        match entry {
            Entry::Movies => open_grid(self, MediaKind::Movie),
            Entry::Series => open_grid(self, MediaKind::Series),
            Entry::Search => self.entry = Some(EntryScreen::new("search", "Search", false)),
            _ => {
                if self.page.take().is_some() {
                    self.favourites.1 = -1;
                }
            }
        }
        self.focus.focus_menu(entry);
        if entry == Entry::Home {
            self.focus.focus_rows();
        }
    }

    /// Opens Home with the menu's focus on `entry` (Back on the list or on a grid, D-327,
    /// D-342), where it stays when a grid's first page comes (D-504).
    pub(super) fn focus_sidebar(&mut self, entry: Entry) {
        self.open = true;
        self.to_rows = ToRows::No;
        self.focus.focus_menu(entry);
    }

    /// The section Home shows, its message for the header (D-327, D-342; a search's
    /// results, M11), and the sidebar's focus: the focused entry when the focus is in the
    /// menu (M11).
    pub(super) fn frame(&self) -> (Entry, String, Option<usize>) {
        let (entry, message) = match &self.page {
            Some((Page::Grid(grid), message)) if grid.kind() == MediaKind::Series => {
                (Entry::Series, (*message).to_owned())
            }
            Some((Page::Grid(_), message)) => (Entry::Movies, (*message).to_owned()),
            Some((Page::Search(search), "")) => (Entry::Search, search.summary()),
            Some((Page::Search(_), message)) => (Entry::Search, (*message).to_owned()),
            None if self.no_key => (Entry::Home, NO_KEY.to_owned()),
            None => (Entry::Home, String::new()),
        };
        let (menu, in_menu) = self.focus.menu();
        (entry, message, in_menu.then_some(menu))
    }
}

/// What an action does on Home (D-327, D-342): the arrows move the focus (a grid asks its
/// next page on its last line), OK picks the focused entry or poster (the banner's buttons
/// open its title's details, `Play` finding its streams, M11), Back on a grid returns
/// to Home; the other keys do nothing. On the details, a stream picked plays on its own,
/// after offering to resume it where it was left, its position saved (D-335), and Home
/// with the details comes back after it (D-345).
pub(super) fn act(state: &mut State, action: Action) {
    if entry::act(state, action) {
        return;
    }
    let home = &mut state.home;
    if let Some(details) = &mut home.details {
        match details.act(action) {
            Outcome::Close => home.details = None,
            Outcome::Ask(query) => home.queries.ask(query),
            Outcome::Pick(play) => {
                let store = state.settings.store();
                match store.and_then(|store| store.resume_at(&play.watch.media_id)) {
                    Some(at) => details.offer_resume(play, at),
                    None => play_stream(state, play),
                }
            }
            Outcome::Play(play) => play_stream(state, play),
            Outcome::Stay => {}
        }
        return;
    }
    match action {
        Action::Up => down(state, -1),
        Action::Down => down(state, 1),
        Action::Left => home.focus.side(-1),
        Action::Right => home.focus.side(1),
        Action::Ok => ok(state),
        Action::Back if home.page.take().is_some() => {
            home.focus_sidebar(Entry::Home);
            home.favourites.1 = -1;
        }
        _ => {}
    }
    let home = &mut state.home;
    let (line, _, _) = home.focus.position();
    if let Some((Page::Grid(grid), _)) = &mut home.page
        && let Some(query) = grid.next(line)
    {
        home.queries.ask(query);
    }
}

/// Down (`by` +1) or Up (−1) on Home; in the menu, the newly focused entry's section shows
/// with the focus left on it (D-492).
fn down(state: &mut State, by: isize) {
    let (before, _) = state.home.focus.menu();
    state.home.focus.down(by);
    let (menu, in_menu) = state.home.focus.menu();
    if in_menu && menu != before {
        sections::show(state, MENU[menu]);
    }
}

/// Plays `play` on its own, its position saved (D-335, D-345).
fn play_stream(state: &mut State, play: Play) {
    log::info(&format!("stremio stream: {}", play.item.title));
    state.watching = Some(Watching::new(play.watch, play.start, Instant::now()));
    state.autoplay.play_once(play.item);
}

/// What OK does on the focused menu entry or poster.
fn ok(state: &mut State) {
    let home = &mut state.home;
    match home.focus.ok() {
        Picked::Entry(entry) => sections::open(state, entry),
        picked @ (Picked::Play | Picked::MoreInfo) => {
            if let Some(banner) = &home.banner {
                let (mut details, query) = DetailsState::new(banner.poster());
                if picked == Picked::Play {
                    details.find_streams(banner.episode());
                }
                home.queries.ask(query);
                home.details = Some(details);
            }
        }
        Picked::Poster { row, column } => {
            if let Some(poster) = poster(home, row, column) {
                let (details, query) = DetailsState::new(&poster);
                home.queries.ask(query);
                home.details = Some(details);
                return;
            }
            let favourite = (home.page.is_none() && row == home.feed_rows.len())
                .then(|| home.favourites.0.get(column).copied())
                .flatten();
            if let Some(index) = favourite {
                state.autoplay.play(index);
            }
        }
    }
}

/// The title at `column` of row `row`: on the grid or search results, or on a feed row;
/// `None` on the favourite channels.
fn poster(home: &HomeScreen, row: usize, column: usize) -> Option<Poster> {
    match &home.page {
        Some((page, _)) => page.rows().get(row)?.1.get(column).cloned(),
        None => home.feed_posters.get(row)?.get(column).cloned(),
    }
}

/// Shows the grid of `kind`, asking its first page.
fn open_grid(home: &mut HomeScreen, kind: MediaKind) {
    let (grid, query) = Grid::new(kind);
    show_page(home, Page::Grid(grid), query);
}

/// Shows `page` in place of Home's rows, asking `query` for it.
fn show_page(home: &mut HomeScreen, page: Page, query: Query) {
    home.queries.ask(query);
    home.page = Some((page, ""));
    home.favourites.1 = -1;
}

/// Shows Home when it is open on the list screen and the settings are closed, with the
/// rows the feed sent and the favourite channels. The feed and the catalog start again
/// when Home shows without a key, or after a Stremio add-on was added, turned on or off or
/// removed (D-345).
pub(super) fn show(window: &Placeholder, state: &mut State, screen: &Screen) {
    take_feed(state);
    take_answers(&mut state.home);
    let visible = *screen == Screen::List && state.home.open && !state.settings.is_open();
    if !visible {
        state.home.logged = None;
        window.set_home(HomeView::default());
        return;
    }
    let stremio = state.settings.take_stremio_changed();
    if stremio || (state.home.logged.is_none() && state.home.no_key) {
        let scripts = state.home.scripts.clone();
        state.home.feed = HomeFeed::start_with(state.settings.store(), scripts.clone());
        state.home.queries = CatalogQueries::start_with(state.settings.store(), scripts);
    }
    rows(state);
    entry::show(window, &state.home);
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
    (home.focus).set_banner(home.banner.is_some() && home.page.is_none());
    let (_, in_menu) = home.focus.menu();
    let (row, column, top) = home.focus.position();
    let (in_banner, button) = home.focus.banner();
    window.set_home(HomeView {
        visible: true,
        in_menu,
        rows: ModelRc::from(Rc::clone(&home.model)),
        banner: (home.banner.as_ref()).map_or_else(BannerView::default, |banner| {
            let poster = banner.poster();
            banner_view(
                poster.kind,
                &poster.title,
                banner.info(),
                index(button),
                &mut home.images,
            )
        }),
        in_banner,
        top: index(top),
        row: index(row),
        column: index(column),
        details: (home.details.as_ref()).map_or_else(DetailsView::default, |details| {
            details_view(details, &mut home.images)
        }),
    });
}
