// SPDX-License-Identifier: GPL-3.0-only
//! An add-on's page in Settings (Chat Master D-372): Settings → Add-ons → the add-on, with
//! whether it is enabled and the version in use. On the screen its name takes the place of
//! the categories.

use egsob_core::{Action, AddonFacts};

use super::SettingsScreen;

/// What a row of an add-on's page is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PageRow {
    /// Enabled or not: OK, Left and Right turn it on or off.
    Enabled,
    /// The version in use, from the image or updated.
    Version,
}

/// The rows of the page of the add-on `facts` tells of, with their labels.
pub fn page_rows(_facts: &AddonFacts) -> Vec<(String, PageRow)> {
    vec![
        ("Enabled".to_owned(), PageRow::Enabled),
        ("Version".to_owned(), PageRow::Version),
    ]
}

/// The version row's value: `1.1.0 (updated)` or `1.0.0 (image)`.
pub fn version_value(facts: &AddonFacts) -> String {
    let from = if facts.updated { "updated" } else { "image" };
    format!("{} ({from})", facts.version)
}

/// What an action on the page asks of the settings screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageOutcome {
    /// Nothing more: the focus may have moved.
    Stay,
    /// Back: return to the Add-ons category.
    Close,
    /// OK, Left or Right on row `row`.
    Row(usize, Action),
}

/// The open page: which loaded add-on, and the focused row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AddonPage {
    index: usize,
    row: usize,
}

impl AddonPage {
    /// The page of loaded add-on `index`, on its first row.
    pub fn new(index: usize) -> Self {
        Self { index, row: 0 }
    }

    /// The loaded add-on's index.
    pub fn index(self) -> usize {
        self.index
    }

    /// The focused row.
    pub fn row(self) -> usize {
        self.row
    }

    /// Does `action` on a page of `rows` rows: Up/Down move, Back closes, OK, Left and Right
    /// are the screen's.
    pub fn act(&mut self, action: Action, rows: usize) -> PageOutcome {
        match action {
            Action::Up => self.row = self.row.saturating_sub(1),
            Action::Down => self.row = (self.row + 1).min(rows.saturating_sub(1)),
            Action::Back => return PageOutcome::Close,
            Action::Ok | Action::Left | Action::Right => return PageOutcome::Row(self.row, action),
            _ => {}
        }
        PageOutcome::Stay
    }

    /// Focuses row `row` of `rows`; past the end, nothing changes.
    pub fn hover(&mut self, row: usize, rows: usize) {
        if row < rows {
            self.row = row;
        }
    }
}

impl SettingsScreen {
    /// OK, Left or Right on loaded add-on `index` of the Add-ons category: OK opens its page,
    /// Left and Right enable or disable it (true when it changed).
    pub(super) fn on_loaded_row(&mut self, index: usize, action: Action) -> bool {
        if action == Action::Ok {
            self.page = Some(AddonPage::new(index));
            return false;
        }
        self.toggle_addon(index)
    }

    /// Does `action` on the open page; true when the add-on was enabled or disabled.
    pub(super) fn on_page(&mut self, action: Action) -> bool {
        let Some((page, rows)) = self.page_and_rows() else {
            self.page = None;
            return false;
        };
        let mut moved = page;
        let outcome = moved.act(action, rows.len());
        self.page = Some(moved);
        match outcome {
            PageOutcome::Close => self.page = None,
            PageOutcome::Row(row, _)
                if rows.get(row).map(|(_, row)| row) == Some(&PageRow::Enabled) =>
            {
                return self.toggle_addon(page.index());
            }
            PageOutcome::Stay | PageOutcome::Row(..) => {}
        }
        false
    }

    /// The open page's add-on name and its rows' labels and values.
    pub(super) fn page_view(&self, page: AddonPage) -> Option<(String, Vec<(String, String)>)> {
        let facts = self.addons.facts(page.index())?;
        let rows = (page_rows(&facts).into_iter())
            .map(|(label, row)| {
                let value = match row {
                    PageRow::Enabled => match self.enabled_value(page.index()).as_str() {
                        "enabled" => "on".to_owned(),
                        "disabled" => "off".to_owned(),
                        other => other.to_owned(),
                    },
                    PageRow::Version => version_value(&facts),
                };
                (label, value)
            })
            .collect();
        Some((facts.name, rows))
    }

    /// The open page and its rows, while the add-on is loaded.
    fn page_and_rows(&self) -> Option<(AddonPage, Vec<(String, PageRow)>)> {
        let page = self.page?;
        let facts = self.addons.facts(page.index())?;
        Some((page, page_rows(&facts)))
    }
}

#[cfg(test)]
mod tests;
