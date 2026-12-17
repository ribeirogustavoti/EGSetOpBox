// SPDX-License-Identifier: GPL-3.0-only
//! Home's focus (Chat Master D-327, D-342): the menu on the left, the banner's buttons
//! (M11) and the poster rows on the right, two rows and six posters on screen; the Movies
//! and Series grids' pages and a search's results. Pure state, tested without a window.

use egsob_core::{HomeRow, MediaKind, Poster, Query};

use super::sidebar::{Entry, MENU};

/// Posters on screen in a row.
pub const POSTERS: usize = 6;

/// Rows on screen.
pub const ROWS: usize = 2;

/// What OK picked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Picked {
    /// A menu entry.
    Entry(Entry),
    /// The banner's `Play` (M11).
    Play,
    /// The banner's `More info` (M11).
    MoreInfo,
    /// Poster `column` of row `row`.
    Poster {
        /// The row.
        row: usize,
        /// The poster in the row.
        column: usize,
    },
}

/// The focus on Home: in the menu, on the banner's buttons, or on a poster of a row, each
/// row keeping its own poster and scroll.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HomeFocus {
    menu: usize,
    in_menu: bool,
    /// The banner shows, the focus is on it, on its button `button`.
    banner: bool,
    in_banner: bool,
    button: usize,
    lengths: Vec<usize>,
    row: usize,
    top: usize,
    columns: Vec<usize>,
    firsts: Vec<usize>,
}

impl HomeFocus {
    /// The rows are now `lengths` posters long. Rows that only grew (a grid's next page,
    /// D-342) keep the focus; other new rows put it on the first row. The focus stays in
    /// the menu when there is no row.
    pub fn set_rows(&mut self, lengths: Vec<usize>) {
        if grew(&self.lengths, &lengths) {
            self.columns.resize(lengths.len(), 0);
            self.firsts.resize(lengths.len(), 0);
            self.lengths = lengths;
        } else if lengths != self.lengths {
            self.columns = vec![0; lengths.len()];
            self.firsts = vec![0; lengths.len()];
            self.row = 0;
            self.top = 0;
            self.lengths = lengths;
        }
        self.in_menu = self.in_menu || self.lengths.is_empty();
    }

    /// The banner shows or not (M11). When it comes, the focus is on its `Play`; a focus in
    /// the menu stays there.
    pub fn set_banner(&mut self, shown: bool) {
        if shown && !self.banner {
            self.in_banner = true;
            self.button = 0;
        }
        self.banner = shown;
        self.in_banner &= shown;
    }

    /// The menu entry `entry` is focused, in the menu (Back to Home, D-342).
    pub fn focus_menu(&mut self, entry: Entry) {
        self.menu = entry.index();
        self.in_menu = true;
    }

    /// Down (`by` +1) or Up (−1): to the next menu entry, or the next row, scrolling the
    /// rows two on screen.
    pub fn down(&mut self, by: isize) {
        if self.in_menu {
            self.menu = step(self.menu, by, MENU.len());
        } else if self.in_banner {
            self.in_banner = by < 0 || self.lengths.is_empty();
        } else if self.banner && self.row == 0 && by < 0 {
            self.in_banner = true;
        } else {
            self.row = step(self.row, by, self.lengths.len());
            self.top = self
                .top
                .min(self.row)
                .max((self.row + 1).saturating_sub(ROWS));
        }
    }

    /// Right (`by` +1) or Left (−1): along the row, to the menu at a row's start, back to
    /// the rows from the menu.
    pub fn side(&mut self, by: isize) {
        if self.in_menu {
            self.in_menu = by < 0 || (self.lengths.is_empty() && !self.banner);
            return;
        }
        if self.in_banner {
            self.in_menu = by < 0 && self.button == 0;
            self.button = step(self.button, by, 2);
            return;
        }
        let column = self.columns[self.row];
        if column == 0 && by < 0 {
            self.in_menu = true;
            return;
        }
        let column = step(column, by, self.lengths[self.row]);
        let first = self.firsts[self.row];
        self.firsts[self.row] = first.min(column).max((column + 1).saturating_sub(POSTERS));
        self.columns[self.row] = column;
    }

    /// What OK picks: the focused entry or poster.
    #[must_use]
    pub fn ok(&self) -> Picked {
        if self.in_menu {
            Picked::Entry(MENU[self.menu])
        } else if self.in_banner {
            [Picked::Play, Picked::MoreInfo][self.button]
        } else {
            Picked::Poster {
                row: self.row,
                column: self.columns[self.row],
            }
        }
    }

    /// The focus goes to the banner's `Play` when it shows, else to the rows (OK on
    /// `Home`), when there are some.
    pub fn focus_rows(&mut self) {
        self.in_banner = self.banner;
        self.button = 0;
        self.in_menu = self.lengths.is_empty() && !self.banner;
    }

    /// Whether the banner shows over the rows, and its focused button: 0 none, 1 `Play`,
    /// 2 `More info`.
    #[must_use]
    pub fn banner(&self) -> (bool, usize) {
        let focused = self.in_banner && !self.in_menu;
        (self.in_banner, if focused { self.button + 1 } else { 0 })
    }

    /// The focused menu entry, and whether the focus is in the menu.
    #[must_use]
    pub fn menu(&self) -> (usize, bool) {
        (self.menu, self.in_menu)
    }

    /// The focused row, its focused poster and the first row on screen.
    #[must_use]
    pub fn position(&self) -> (usize, usize, usize) {
        (
            self.row,
            self.columns.get(self.row).copied().unwrap_or(0),
            self.top,
        )
    }

    /// The first poster on screen of row `row`.
    #[must_use]
    pub fn first(&self, row: usize) -> usize {
        self.firsts.get(row).copied().unwrap_or(0)
    }
}

/// A grid of TMDB's popular movies or series (D-342): six posters a line, the next page
/// asked when the focus reaches the last line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grid {
    kind: MediaKind,
    pages: Vec<Vec<Poster>>,
    total: u32,
    asked: u32,
}

impl Grid {
    /// A grid of `kind`, and the query for its first page.
    pub fn new(kind: MediaKind) -> (Self, Query) {
        let grid = Self {
            kind,
            pages: Vec::new(),
            total: 1,
            asked: 1,
        };
        (grid, Query::Popular { kind, page: 1 })
    }

    /// Movies or series.
    pub fn kind(&self) -> MediaKind {
        self.kind
    }

    /// Takes page `page` (from 1) of `total` pages; true when it is the first to come.
    pub fn take(&mut self, page: u32, total: u32, posters: Vec<Poster>) -> bool {
        let first = self.pages.is_empty();
        let at = usize::try_from(page.max(1) - 1).unwrap_or_default();
        if self.pages.len() <= at {
            self.pages.resize(at + 1, Vec::new());
        }
        self.pages[at] = posters;
        self.total = total;
        first
    }

    /// The posters, six a line.
    pub fn lines(&self) -> Vec<Vec<Poster>> {
        let all: Vec<Poster> = self.pages.iter().flatten().cloned().collect();
        all.chunks(POSTERS).map(<[Poster]>::to_vec).collect()
    }

    /// The query for the next page when the focus is on line `line`: on the last line,
    /// once every page asked has come, while there are more.
    pub fn next(&mut self, line: usize) -> Option<Query> {
        let lines = self
            .pages
            .iter()
            .map(Vec::len)
            .sum::<usize>()
            .div_ceil(POSTERS);
        let loaded = u32::try_from(self.pages.len()).unwrap_or(u32::MAX);
        if line + 1 < lines || loaded < self.asked || self.asked >= self.total {
            return None;
        }
        self.asked += 1;
        Some(Query::Popular {
            kind: self.kind,
            page: self.asked,
        })
    }
}

/// A search on TMDB and in the Stremio catalogs (D-331, D-342) and the titles found: TMDB's,
/// and a row per catalog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Search {
    text: String,
    found: Option<(Vec<Poster>, Vec<HomeRow>)>,
}

impl Search {
    /// A search for `text`, and its query.
    pub fn new(text: String) -> (Self, Query) {
        let query = Query::Search(text.clone());
        (Self { text, found: None }, query)
    }

    /// Takes the titles found for `text` on TMDB and in `catalogs` when it is this search's;
    /// how many were found the first time they come (for the journal).
    pub fn take(
        &mut self,
        text: &str,
        posters: Vec<Poster>,
        catalogs: Vec<HomeRow>,
    ) -> Option<usize> {
        if text != self.text {
            return None;
        }
        let first = self.found.is_none();
        let count = posters.len() + catalogs.iter().map(|row| row.posters.len()).sum::<usize>();
        self.found = Some((posters, catalogs));
        first.then_some(count)
    }

    /// The header's message once the titles came, e.g. `5 results for “in”` (M11).
    pub fn summary(&self) -> String {
        let Some((found, catalogs)) = &self.found else {
            return String::new();
        };
        let count = found.len() + catalogs.iter().map(|row| row.posters.len()).sum::<usize>();
        let plural = if count == 1 { "" } else { "s" };
        format!("{count} result{plural} for “{}”", self.text)
    }
}

/// What Home shows in place of its own rows (D-342).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Page {
    /// The Movies or Series grid.
    Grid(Grid),
    /// A search's results.
    Search(Search),
}

impl Page {
    /// The rows: a grid's lines (untitled), or a search's titles as one grid, the movies
    /// then the series, then each Stremio catalog's (D-331, M11).
    pub fn rows(&self) -> Vec<(String, Vec<Poster>)> {
        match self {
            Self::Grid(grid) => (grid.lines().into_iter())
                .map(|line| (String::new(), line))
                .collect(),
            Self::Search(search) => {
                let (found, catalogs) = search.found.clone().unwrap_or_default();
                let all: Vec<Poster> = [MediaKind::Movie, MediaKind::Series]
                    .into_iter()
                    .flat_map(|kind| found.iter().filter(move |p| p.kind == kind).cloned())
                    .chain(catalogs.into_iter().flat_map(|row| row.posters))
                    .collect();
                (all.chunks(POSTERS))
                    .map(|line| (String::new(), line.to_vec()))
                    .collect()
            }
        }
    }
}

/// Whether `new` is `old` with more rows or a longer last row, and not empty before.
fn grew(old: &[usize], new: &[usize]) -> bool {
    let Some((last, before)) = old.split_last() else {
        return false;
    };
    new.len() >= old.len()
        && new[..before.len()] == *before
        && new[before.len()] >= *last
        && new != old
}

/// `at` moved by `by` within `0..len`, stopping at the ends.
fn step(at: usize, by: isize, len: usize) -> usize {
    at.saturating_add_signed(by).min(len.saturating_sub(1))
}

#[cfg(test)]
mod tests;
