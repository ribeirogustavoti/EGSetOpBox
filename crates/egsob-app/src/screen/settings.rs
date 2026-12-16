// SPDX-License-Identifier: GPL-3.0-only
//! The settings screen's categories, rows and focus (Chat Master D-269, D-274, D-289,
//! D-332).

use egsob_core::Action;

/// A category of the settings screen, in screen order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Category {
    /// The keys of the online services.
    ApiKeys,
    /// The user of the subtitle service.
    OpenSubtitles,
    /// The user of RTBF Auvio.
    Auvio,
    /// The loaded add-ons, each enabled or disabled, then the Stremio add-ons.
    Addons,
    /// The log level.
    Logging,
    /// Facts about the box.
    About,
}

/// The TMDB key's name in the store (D-274).
const TMDB_KEY: Option<&str> = Some("tmdb.api_key");

/// The subtitle service's key's name in the store (D-274).
const OPENSUBTITLES_KEY: Option<&str> = Some("opensubtitles.api_key");

/// The categories, top to bottom.
pub const CATEGORIES: [Category; 6] = [
    Category::ApiKeys,
    Category::OpenSubtitles,
    Category::Auvio,
    Category::Addons,
    Category::Logging,
    Category::About,
];

impl Category {
    /// The name on the left.
    pub fn name(self) -> &'static str {
        match self {
            Self::ApiKeys => "API keys",
            Self::OpenSubtitles => "OpenSubtitles account",
            Self::Auvio => "RTBF Auvio account",
            Self::Addons => "Add-ons",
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
            Self::Auvio => &["E-mail", "Password"],
            Self::Addons => &[],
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
            Self::Auvio => &[Some("auvio.username"), Some("auvio.password")],
            Self::Addons | Self::Logging | Self::About => &[],
        };
        names.get(row).copied().flatten()
    }

    /// The name in the store of the secret a Clear row `row` removes, if it is one (D-277).
    pub fn cleared(self, row: usize) -> Option<&'static str> {
        let names: &[Option<&str>] = match self {
            Self::ApiKeys => &[None, TMDB_KEY, None, OPENSUBTITLES_KEY],
            Self::OpenSubtitles | Self::Auvio | Self::Addons | Self::Logging | Self::About => &[],
        };
        names.get(row).copied().flatten()
    }
}

/// What an action on the settings screen asks of the app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Nothing more: the focus may have moved.
    Stay,
    /// Back on the categories: return to the list.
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

/// The focused category, and the focused row once the category is entered.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct SettingsFocus {
    category: usize,
    row: Option<usize>,
    /// How many rows [`Category::Addons`] has.
    addons: usize,
}

impl SettingsFocus {
    /// The focus on the first category, with `addons` add-on rows.
    pub fn new(addons: usize) -> Self {
        Self {
            addons,
            ..Self::default()
        }
    }

    /// Sets how many rows [`Category::Addons`] has (a Stremio add-on was added or
    /// removed); a focused row past the end moves to the last one.
    pub fn set_addon_rows(&mut self, addons: usize) {
        self.addons = addons;
        if self.category() == Category::Addons
            && let Some(row) = self.row
        {
            self.row = Some(row.min(addons.saturating_sub(1)));
        }
    }

    /// How many rows the focused category has.
    pub fn rows(&self) -> usize {
        match self.category() {
            Category::Addons => self.addons,
            category => category.labels().len(),
        }
    }

    /// The focused category.
    pub fn category(&self) -> Category {
        CATEGORIES[self.category]
    }

    /// The index of the focused category.
    pub fn category_index(&self) -> usize {
        self.category
    }

    /// The focused row, when the category is entered.
    pub fn row(&self) -> Option<usize> {
        self.row
    }

    /// Does `action` (D-269): Up/Down move, Right or OK enter the category when it has rows,
    /// Back goes up a level and finally closes the screen; OK, Left and Right on a row are
    /// the app's.
    pub fn act(&mut self, action: Action) -> Outcome {
        match self.row {
            None => self.on_categories(action),
            Some(row) => self.on_rows(row, action),
        }
    }

    /// Focuses category `index`, on the categories; past the end, nothing changes.
    pub fn hover_category(&mut self, index: usize) {
        if index < CATEGORIES.len() {
            self.category = index;
            self.row = None;
        }
    }

    /// Focuses row `row` of the focused category; past its end, nothing changes.
    pub fn hover_row(&mut self, row: usize) {
        if row < self.rows() {
            self.row = Some(row);
        }
    }

    fn on_categories(&mut self, action: Action) -> Outcome {
        match action {
            Action::Up => self.category = self.category.saturating_sub(1),
            Action::Down => self.category = (self.category + 1).min(CATEGORIES.len() - 1),
            Action::Right | Action::Ok if self.rows() > 0 => self.row = Some(0),
            Action::Back => return Outcome::Close,
            _ => {}
        }
        Outcome::Stay
    }

    fn on_rows(&mut self, row: usize, action: Action) -> Outcome {
        let last = self.rows().saturating_sub(1);
        match action {
            Action::Up => self.row = Some(row.saturating_sub(1)),
            Action::Down => self.row = Some((row + 1).min(last)),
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
