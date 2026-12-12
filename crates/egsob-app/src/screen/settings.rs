// SPDX-License-Identifier: GPL-3.0-only
//! The settings screen's categories, rows and focus (Chat Master D-269, D-274).

use egsob_core::Action;

/// A category of the settings screen, in screen order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Category {
    /// The keys of the online services.
    ApiKeys,
    /// The user of the subtitle service.
    OpenSubtitles,
    /// The log level.
    Logging,
    /// Facts about the box.
    About,
}

/// The categories, top to bottom.
pub const CATEGORIES: [Category; 4] = [
    Category::ApiKeys,
    Category::OpenSubtitles,
    Category::Logging,
    Category::About,
];

impl Category {
    /// The name on the left.
    pub fn name(self) -> &'static str {
        match self {
            Self::ApiKeys => "API keys",
            Self::OpenSubtitles => "OpenSubtitles account",
            Self::Logging => "Logging",
            Self::About => "About",
        }
    }

    /// The names of its rows, top to bottom.
    pub fn labels(self) -> &'static [&'static str] {
        match self {
            Self::ApiKeys => &["TMDB API key", "OpenSubtitles API key"],
            Self::OpenSubtitles => &["Username", "Password"],
            Self::Logging => &["Log level"],
            Self::About => &["Version", "Address", "Database", "Secret key"],
        }
    }

    /// The name in the store of the secret row `row` holds, if it holds one (D-274).
    pub fn secret(self, row: usize) -> Option<&'static str> {
        let names: &[&str] = match self {
            Self::ApiKeys => &["tmdb.api_key", "opensubtitles.api_key"],
            Self::OpenSubtitles => &["opensubtitles.username", "opensubtitles.password"],
            Self::Logging | Self::About => &[],
        };
        names.get(row).copied()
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
}

impl SettingsFocus {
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

    /// Does `action` (D-269): Up/Down move, Right or OK enter the category, Back goes up a
    /// level and finally closes the screen; OK, Left and Right on a row are the app's.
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
        if row < self.category().labels().len() {
            self.row = Some(row);
        }
    }

    fn on_categories(&mut self, action: Action) -> Outcome {
        match action {
            Action::Up => self.category = self.category.saturating_sub(1),
            Action::Down => self.category = (self.category + 1).min(CATEGORIES.len() - 1),
            Action::Right | Action::Ok => self.row = Some(0),
            Action::Back => return Outcome::Close,
            _ => {}
        }
        Outcome::Stay
    }

    fn on_rows(&mut self, row: usize, action: Action) -> Outcome {
        let last = self.category().labels().len() - 1;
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
