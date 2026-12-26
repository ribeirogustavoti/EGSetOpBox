// SPDX-License-Identifier: GPL-3.0-only
//! The rows of the Add-ons section (Chat Master D-289, D-402, D-483): the Stremio account,
//! `Add Stremio add-on`, the loaded add-ons, then the Stremio add-ons; each loaded add-on's
//! state, and turning it on or off.

use egsob_core::{AddonSummary, log};
use slint::{ModelRc, VecModel};

use super::{SettingsScreen, index};
use crate::screen::frame::count;
use crate::screen::settings::{ROWS, SettingsFocus};
use crate::screen::tile::{hue, initials};
use crate::ui::{AddonItem, AddonsView};

/// The first row.
const ACCOUNT_TITLE: &str = "Stremio account";

/// The second row.
const ADD_TITLE: &str = "Add Stremio add-on";

/// A row of the Add-ons section.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddonRow {
    /// The Stremio account.
    Account,
    /// `Add Stremio add-on`.
    Add,
    /// The loaded add-on at this index.
    Loaded(usize),
    /// The stored Stremio add-on at this index.
    Stremio(usize),
}

impl AddonRow {
    /// Row `row` of the section with `loaded` loaded add-ons.
    pub fn at(row: usize, loaded: usize) -> Self {
        match row.checked_sub(2) {
            None if row == 0 => Self::Account,
            None => Self::Add,
            Some(index) if index < loaded => Self::Loaded(index),
            Some(index) => Self::Stremio(index - loaded),
        }
    }
}

impl SettingsScreen {
    /// What row `row` of the section is.
    pub(super) fn addon_at(&self, row: usize) -> AddonRow {
        AddonRow::at(row, self.addons.names().count())
    }

    /// The Add-ons page with `focus`: the rows on screen; nothing for the settings.
    pub(super) fn addons_view(&self, focus: &SettingsFocus) -> AddonsView {
        if !focus.is_addons() {
            return AddonsView::default();
        }
        let top = focus.top();
        let rows: Vec<AddonItem> = ((top..self.addon_rows()).take(ROWS))
            .map(|row| self.addon_item(row, focus.on_trash()))
            .collect();
        AddonsView {
            visible: true,
            rows: ModelRc::new(VecModel::from(rows)),
            focus: index(focus.row().unwrap_or_default() - top),
            on_trash: focus.on_trash(),
        }
    }

    /// What row `row` shows (D-401, D-483): the account's state in the first row's field
    /// (its question when `on_trash`), `adding…` in the second row's field while an add-on is
    /// being added, and an add-on's switch, or why the database cannot tell its state.
    fn addon_item(&self, row: usize, on_trash: bool) -> AddonItem {
        match self.addon_at(row) {
            AddonRow::Account => AddonItem {
                add: true,
                name: ACCOUNT_TITLE.into(),
                state: self.stremio.account_state(on_trash).into(),
                ..AddonItem::default()
            },
            AddonRow::Add => AddonItem {
                add: true,
                name: ADD_TITLE.into(),
                state: if self.stremio.is_adding() {
                    "adding…"
                } else {
                    ""
                }
                .into(),
                ..AddonItem::default()
            },
            AddonRow::Loaded(index) => self.loaded_item(index),
            AddonRow::Stremio(index) => AddonItem {
                stremio: true,
                on: self.stremio.is_on(index),
                ..named_item(self.stremio.name(index))
            },
        }
    }

    /// The row of loaded add-on `index`, with its description, version and channels.
    fn loaded_item(&self, index: usize) -> AddonItem {
        let name = (self.addons.names().nth(index)).map_or("", |(_, name)| name);
        let state = self.enabled_value(index);
        let on = state == "enabled";
        let known = on || state == "disabled";
        let mut item = AddonItem {
            on,
            state: if known { "" } else { state.as_str() }.into(),
            ..named_item(name)
        };
        if let Some(summary) = self.addons.summary(index) {
            item.facts = facts(&summary).into();
            item.description = summary.description.into();
        }
        item
    }

    /// How many add-ons are on: the box's enabled add-ons and the Stremio add-ons turned
    /// on (the Sources box, M11).
    pub fn addons_on(&self) -> usize {
        self.addons.enabled_count(self.store()) + self.stremio.enabled_count()
    }

    /// Enables loaded add-on `index` when it is disabled, else disables it, and writes `add-on
    /// <id> enabled|disabled` (D-289); with a database only. True when it changed.
    pub(super) fn toggle_addon(&self, index: usize) -> bool {
        let (Some((id, _)), Ok(store)) = (self.addons.names().nth(index), &self.store) else {
            return false;
        };
        // Enabled unless the table says disabled, as for the list (D-288).
        let enabled = matches!(store.addon_enabled(id), Ok(Some(false)));
        match store.set_addon_enabled(id, enabled) {
            Ok(()) => {
                let state = if enabled { "enabled" } else { "disabled" };
                log::info(&format!("add-on {id} {state}"));
                true
            }
            Err(error) => {
                log::warn(&format!("add-on {id}: {error}"));
                false
            }
        }
    }

    /// Loaded add-on `index`'s state: `enabled` or `disabled`; `unavailable` without a
    /// database, where every add-on is enabled.
    pub(super) fn enabled_value(&self, index: usize) -> String {
        let (Some((id, _)), Ok(store)) = (self.addons.names().nth(index), &self.store) else {
            return "unavailable".to_owned();
        };
        match store.addon_enabled(id) {
            Ok(Some(false)) => "disabled".to_owned(),
            Ok(_) => "enabled".to_owned(),
            Err(error) => {
                log::warn(&format!("add-on {id}: {error}"));
                "unreadable".to_owned()
            }
        }
    }
}

/// The row of the add-on `name`, with its tile.
fn named_item(name: &str) -> AddonItem {
    AddonItem {
        name: name.into(),
        initials: initials(name).into(),
        hue: hue(name),
        ..AddonItem::default()
    }
}

/// An add-on's version and how many channels it gives: `1.1.0 · 3 channels`.
fn facts(summary: &AddonSummary) -> String {
    let channels = count(summary.channels, "channel", "");
    format!("{} · {channels}", summary.version)
}

#[cfg(test)]
mod tests;
