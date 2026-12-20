// SPDX-License-Identifier: GPL-3.0-only
//! An add-on's page in Settings (Chat Master D-372): Settings → Add-ons → the add-on, with
//! whether it is enabled, the version in use and, for an add-on with an account, its user
//! name and password. On the screen it is one card, with its tile and its name (D-400).

use egsob_core::{Action, AddonFacts};

use super::{PASSWORD, SettingsScreen, text_row};
use crate::screen::entry_screen::EntryScreen;
use crate::ui::SettingsRow;

/// What a row of an add-on's page is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PageRow {
    /// Enabled or not: OK, Left and Right turn it on or off.
    Enabled,
    /// The version in use, from the image or updated.
    Version,
    /// A secret of its account: OK opens the text-entry screen for it.
    Secret(String),
}

/// The rows of the page of the add-on `facts` tells of, with their labels.
/// The account's secrets keep their names, e.g. `auvio.username` and `auvio.password`.
pub fn page_rows(facts: &AddonFacts) -> Vec<(String, PageRow)> {
    let mut rows = vec![
        ("Enabled".to_owned(), PageRow::Enabled),
        ("Version".to_owned(), PageRow::Version),
    ];
    if let Some(account) = &facts.account {
        let user = PageRow::Secret(format!("{account}.username"));
        let password = PageRow::Secret(format!("{account}{PASSWORD}"));
        rows.push((facts.account_label.clone(), user));
        rows.push(("Password".to_owned(), password));
    }
    rows
}

/// The version row's value: `1.1.0 (updated)` or `1.0.0 (image)`.
pub fn version_value(facts: &AddonFacts) -> String {
    let from = if facts.updated { "updated" } else { "image" };
    format!("{} ({from})", facts.version)
}

/// The `Enabled` row of an add-on whose state is `state`: a switch for `enabled` and
/// `disabled`, else the state itself.
fn enabled_row(label: String, state: String) -> SettingsRow {
    let on = state == "enabled";
    if on || state == "disabled" {
        return SettingsRow {
            switch: true,
            on,
            ..text_row(label, String::new())
        };
    }
    text_row(label, state)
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
        let PageOutcome::Row(row, action) = outcome else {
            self.page = self.page.filter(|_| outcome == PageOutcome::Stay);
            return false;
        };
        match rows.into_iter().nth(row) {
            Some((_, PageRow::Enabled)) => return self.toggle_addon(page.index()),
            Some((label, PageRow::Secret(name))) if action == Action::Ok && self.store.is_ok() => {
                let hidden = name.ends_with(PASSWORD);
                self.entry = Some(EntryScreen::new(name, label, hidden));
            }
            _ => {}
        }
        false
    }

    /// The open page's add-on name and its rows; `Enabled` is a switch, unless the database
    /// cannot tell.
    pub(super) fn page_view(&self, page: AddonPage) -> Option<(String, Vec<SettingsRow>)> {
        let facts = self.addons.facts(page.index())?;
        let rows = (page_rows(&facts).into_iter())
            .map(|(label, row)| match row {
                PageRow::Enabled => enabled_row(label, self.enabled_value(page.index())),
                PageRow::Version => text_row(label, version_value(&facts)),
                PageRow::Secret(name) => text_row(label, self.secret_value(&name)),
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
