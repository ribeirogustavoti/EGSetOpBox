// SPDX-License-Identifier: GPL-3.0-only
//! The settings screen's categories, rows and focus (Chat Master D-269, D-274, D-289,
//! D-332); the Add-ons section is the same screen with the add-ons only (M11).

use egsob_core::Action;

/// A category of the settings screen, in screen order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Category {
    /// The keys of the online services.
    ApiKeys,
    /// The user of the subtitle service.
    OpenSubtitles,
    /// How subtitles look.
    Subtitles,
    /// The loaded add-ons, each with its page and its account (D-372), then the Stremio
    /// add-ons: the Add-ons section's only category.
    Addons,
    /// The torrent engine's memory and upload (D-418, D-419).
    Torrents,
    /// The Bluetooth speakers: a search, then the speakers found (M8).
    Bluetooth,
    /// The log level.
    Logging,
    /// Facts about the box.
    About,
}

/// The TMDB key's name in the store (D-274).
const TMDB_KEY: Option<&str> = Some("tmdb.api_key");

/// The subtitle service's key's name in the store (D-274).
const OPENSUBTITLES_KEY: Option<&str> = Some("opensubtitles.api_key");

/// The settings' categories, top to bottom.
pub const CATEGORIES: [Category; 7] = [
    Category::ApiKeys,
    Category::OpenSubtitles,
    Category::Subtitles,
    Category::Torrents,
    Category::Bluetooth,
    Category::Logging,
    Category::About,
];

/// The rows on screen; only the Add-ons section has more (D-401).
pub const ROWS: usize = 6;

/// The Add-ons section's category.
pub const ADDONS: [Category; 1] = [Category::Addons];

impl Category {
    /// The name on the left.
    pub fn name(self) -> &'static str {
        match self {
            Self::ApiKeys => "API keys",
            Self::OpenSubtitles => "OpenSubtitles account",
            Self::Subtitles => "Subtitles",
            Self::Addons => "Add-ons",
            Self::Torrents => "Torrents",
            Self::Bluetooth => "Bluetooth",
            Self::Logging => "Logging",
            Self::About => "About",
        }
    }

    /// The names of its rows, top to bottom; none for [`Category::Addons`], whose rows are
    /// the loaded add-ons.
    pub fn labels(self) -> &'static [&'static str] {
        match self {
            Self::ApiKeys => &[
                "TMDB API key",
                "Clear TMDB API key",
                "OpenSubtitles API key",
                "Clear OpenSubtitles API key",
            ],
            Self::OpenSubtitles => &["Username", "Password"],
            Self::Subtitles => &["Size"],
            Self::Addons => &[],
            Self::Torrents => &["Memory for pieces", "Upload limit"],
            Self::Bluetooth => &["Search for speakers"],
            Self::Logging => &["Log level"],
            Self::About => &["Version", "Address", "Database", "Secret key"],
        }
    }

    /// The name in the store of the secret row `row` holds, if it holds one (D-274).
    pub fn secret(self, row: usize) -> Option<&'static str> {
        let names: &[Option<&str>] = match self {
            Self::ApiKeys => &[TMDB_KEY, None, OPENSUBTITLES_KEY, None],
            Self::OpenSubtitles => &[
                Some("opensubtitles.username"),
                Some("opensubtitles.password"),
            ],
            Self::Subtitles
            | Self::Addons
            | Self::Torrents
            | Self::Bluetooth
            | Self::Logging
            | Self::About => &[],
        };
        names.get(row).copied().flatten()
    }

    /// The name in the store of the secret a Clear row `row` removes, if it is one (D-277).
    pub fn cleared(self, row: usize) -> Option<&'static str> {
        let names: &[Option<&str>] = match self {
            Self::ApiKeys => &[None, TMDB_KEY, None, OPENSUBTITLES_KEY],
            Self::OpenSubtitles
            | Self::Subtitles
            | Self::Addons
            | Self::Torrents
            | Self::Bluetooth
            | Self::Logging
            | Self::About => &[],
        };
        names.get(row).copied().flatten()
    }
}

/// What an action on the settings screen asks of the app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Nothing more: the focus may have moved.
    Stay,
    /// Back on the categories, or on the Add-ons section's rows: the focus goes to the
    /// sidebar.
    Close,
    /// OK, Left or Right on row `row` of `category`: the app acts on that row.
    Row {
        /// The focused category.
        category: Category,
        /// The focused row.
        row: usize,
        /// OK, Left or Right.
        action: Action,
    },
}

/// The categories shown, the focused category, and the focused row once the category is
/// entered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsFocus {
    list: &'static [Category],
    category: usize,
    row: Option<usize>,
    /// The first row on screen.
    top: usize,
    /// The focus is on the trash of the focused row (D-402).
    on_trash: bool,
    /// How many rows [`Category::Addons`] has.
    addons: usize,
    /// How many speakers [`Category::Bluetooth`] lists under its search.
    speakers: usize,
}

impl Default for SettingsFocus {
    fn default() -> Self {
        Self::new(0)
    }
}

impl SettingsFocus {
    /// The settings, the focus on the first category, with `addons` add-on rows.
    pub fn new(addons: usize) -> Self {
        Self {
            list: &CATEGORIES,
            category: 0,
            row: None,
            top: 0,
            on_trash: false,
            addons,
            speakers: 0,
        }
    }

    /// The Add-ons section of `addons` rows, the focus on its first add-on, under the Stremio
    /// account, `Browse add-ons` and `Add Stremio add-on` (D-402, D-484, D-486).
    pub fn addons(addons: usize) -> Self {
        Self {
            list: &ADDONS,
            row: addons.checked_sub(1).map(|last| last.min(3)),
            ..Self::new(addons)
        }
    }

    /// The categories shown, top to bottom.
    pub fn categories(&self) -> &'static [Category] {
        self.list
    }

    /// Whether this is the Add-ons section.
    pub fn is_addons(&self) -> bool {
        self.list == ADDONS
    }

    /// Sets how many rows [`Category::Addons`] has (a Stremio add-on was added or
    /// removed); a focused row past the end moves to the last one, and the focus leaves the
    /// trash.
    pub fn set_addon_rows(&mut self, addons: usize) {
        self.addons = addons;
        if self.category() == Category::Addons
            && let Some(row) = self.row
        {
            self.focus_row(row.min(addons.saturating_sub(1)));
        }
    }

    /// Sets how many speakers [`Category::Bluetooth`] lists; a focused row past the end
    /// moves to the last one.
    pub fn set_speaker_rows(&mut self, speakers: usize) {
        self.speakers = speakers;
        if self.category() == Category::Bluetooth
            && let Some(row) = self.row
        {
            self.focus_row(row.min(speakers));
        }
    }

    /// How many rows the focused category has.
    pub fn rows(&self) -> usize {
        match self.category() {
            Category::Addons => self.addons,
            Category::Bluetooth => 1 + self.speakers,
            category => category.labels().len(),
        }
    }

    /// The focused category.
    pub fn category(&self) -> Category {
        self.list[self.category]
    }

    /// The index of the focused category.
    pub fn category_index(&self) -> usize {
        self.category
    }

    /// The focused row, when the category is entered.
    pub fn row(&self) -> Option<usize> {
        self.row
    }

    /// Whether the focus is on the trash of the focused row.
    pub fn on_trash(&self) -> bool {
        self.on_trash
    }

    /// Puts the focus on the trash of the focused row, or back on the row. Any move to a
    /// row leaves the trash, so that OK there never removes by surprise.
    pub fn set_on_trash(&mut self, on_trash: bool) {
        self.on_trash = on_trash && self.row.is_some();
    }

    /// The first row on screen.
    pub fn top(&self) -> usize {
        self.top
    }

    /// Focuses `row` and scrolls it on screen, with no empty place under the last row.
    fn focus_row(&mut self, row: usize) {
        self.row = Some(row);
        let last_top = self.rows().saturating_sub(ROWS);
        self.top =
            (self.top.min(row)).clamp((row + 1).saturating_sub(ROWS).min(last_top), last_top);
        self.on_trash = false;
    }

    /// Does `action` (D-269): Up/Down move, Right or OK enter the category when it has rows,
    /// Back goes up a level and finally to the sidebar (the Add-ons section's rows straight
    /// to it); OK, Left and Right on a row are the app's.
    pub fn act(&mut self, action: Action) -> Outcome {
        match self.row {
            None => self.on_categories(action),
            Some(row) => self.on_rows(row, action),
        }
    }

    /// Focuses category `index`, on the categories; past the end, nothing changes.
    pub fn hover_category(&mut self, index: usize) {
        if index < self.list.len() {
            self.category = index;
            self.row = None;
        }
    }

    /// Focuses the row at place `place` on screen of the focused category; past its end,
    /// nothing changes.
    pub fn hover_row(&mut self, place: usize) {
        let row = self.top + place;
        if row < self.rows() {
            self.focus_row(row);
        }
    }

    fn on_categories(&mut self, action: Action) -> Outcome {
        match action {
            Action::Up => self.category = self.category.saturating_sub(1),
            Action::Down => self.category = (self.category + 1).min(self.list.len() - 1),
            Action::Right | Action::Ok if self.rows() > 0 => self.row = Some(0),
            Action::Back => return Outcome::Close,
            _ => {}
        }
        Outcome::Stay
    }

    fn on_rows(&mut self, row: usize, action: Action) -> Outcome {
        let last = self.rows().saturating_sub(1);
        match action {
            Action::Up => self.focus_row(row.saturating_sub(1)),
            Action::Down => self.focus_row((row + 1).min(last)),
            Action::Back if self.is_addons() => {
                self.on_trash = false;
                return Outcome::Close;
            }
            Action::Back => self.row = None,
            Action::Ok | Action::Left | Action::Right => {
                return Outcome::Row {
                    category: self.category(),
                    row,
                    action,
                };
            }
            _ => {}
        }
        Outcome::Stay
    }
}

#[cfg(test)]
mod tests;
