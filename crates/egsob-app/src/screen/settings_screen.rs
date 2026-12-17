// SPDX-License-Identifier: GPL-3.0-only
//! The settings screen on the window: opened from the list's last row, its actions and its
//! rows (Chat Master D-269, D-274, D-289, D-332).

use egsob_core::{Action, Channel, LoadedAddons, SecretStatus, Store, channel_list, log};
use slint::{ModelRc, SharedString, VecModel};

use super::entry_screen::{EntryOutcome, EntryScreen};
use super::settings::{CATEGORIES, Category, Outcome, SettingsFocus};
use crate::logging::{LOG_LEVEL_SETTING, Logging};
use crate::ui::{Placeholder, SettingsRow};
use stremio::{STREMIO_URL, StremioRows};

mod stremio;

/// The list's last row, which opens the settings screen (D-269).
pub const SETTINGS_TITLE: &str = "Settings";

/// The secret shown without its last characters (D-269).
const PASSWORD: &str = ".password";

/// The settings screen's focus while it is open, the text-entry screen over it, and what
/// its rows show.
pub struct SettingsScreen {
    focus: Option<SettingsFocus>,
    entry: Option<EntryScreen>,
    store: Result<Store, String>,
    logging: Logging,
    addons: LoadedAddons,
    stremio: StremioRows,
}

impl SettingsScreen {
    /// A closed screen over `store` (or why it did not open), `logging` and the loaded
    /// `addons`.
    pub fn new(store: Result<Store, String>, logging: Logging, addons: LoadedAddons) -> Self {
        let stremio = StremioRows::load(store.as_ref().ok());
        Self {
            focus: None,
            entry: None,
            store,
            logging,
            addons,
            stremio,
        }
    }

    /// The store, when it opened.
    pub fn store(&self) -> Option<&Store> {
        self.store.as_ref().ok()
    }

    /// Shows the add-ons loaded again after an update (D-371).
    pub fn set_addons(&mut self, addons: LoadedAddons) {
        self.addons = addons;
    }

    /// Whether the screen is open.
    pub fn is_open(&self) -> bool {
        self.focus.is_some()
    }

    /// Opens the screen on the first category.
    pub fn open(&mut self) {
        self.focus = Some(SettingsFocus::new(self.addon_rows()));
    }

    /// Does `action` on the open screen, or on the text-entry screen over it; Back on the
    /// categories closes it. True when an add-on was enabled or disabled.
    pub fn act(&mut self, action: Action) -> bool {
        if let Some(entry) = &mut self.entry {
            let outcome = entry.act(action);
            self.finish_entry(outcome);
            return false;
        }
        let Some(focus) = &mut self.focus else {
            return false;
        };
        match focus.act(action) {
            Outcome::Close => self.focus = None,
            Outcome::Row {
                category: Category::Logging,
                action,
                ..
            } => self.step_level(action == Action::Left),
            Outcome::Row {
                category: Category::Addons,
                row,
                action,
            } => return self.on_addon_row(row, action),
            Outcome::Row {
                category,
                row,
                action: Action::Ok,
            } => {
                self.edit(category, row);
                self.clear(category, row);
            }
            Outcome::Stay | Outcome::Row { .. } => {}
        }
        false
    }

    /// Marks `channel` as a favourite or not and writes `channel "<name>" favourite on|off`
    /// (D-308); with a database only. True when it was stored.
    pub fn set_favourite(&self, channel: &Channel, favourite: bool) -> bool {
        let name = &channel.name;
        let stored = match &self.store {
            Ok(store) => store
                .set_favourite(channel, favourite)
                .map_err(|error| error.to_string()),
            Err(error) => Err(error.clone()),
        };
        match stored {
            Ok(()) => {
                let state = if favourite { "on" } else { "off" };
                log::info(&format!("channel \"{name}\" favourite {state}"));
                true
            }
            Err(error) => {
                log::warn(&format!("channel \"{name}\": {error}"));
                false
            }
        }
    }

    /// The channel list of the enabled add-ons, with the favourites (D-305).
    pub fn channels(&self) -> Vec<Channel> {
        channel_list(&self.addons, self.store.as_ref().ok())
    }

    /// The mouse is over key `index` of the text-entry screen (D-251).
    pub fn hover_key(&mut self, index: i32) {
        if let (Some(entry), Ok(index)) = (&mut self.entry, usize::try_from(index)) {
            entry.hover(index);
        }
    }

    /// Takes what a USB keyboard typed on the text-entry screen (D-270).
    pub fn typed(&mut self, text: &str) {
        if let Some(entry) = &mut self.entry {
            let outcome = entry.typed(text);
            self.finish_entry(outcome);
        }
    }

    /// Closes the text-entry screen on Done, storing the text, or on Cancel.
    fn finish_entry(&mut self, outcome: EntryOutcome) {
        let Some(entry) = &self.entry else {
            return;
        };
        let name = entry.name();
        match outcome {
            EntryOutcome::Stay => return,
            EntryOutcome::Done(text) if name == STREMIO_URL => self.stremio.add(&text),
            EntryOutcome::Done(text) => self.store_secret(name, &text),
            EntryOutcome::Cancel => {}
        }
        self.entry = None;
    }

    /// OK on a secret's row opens the text-entry screen for it, with a database (D-270).
    fn edit(&mut self, category: Category, row: usize) {
        if let (Some(name), Some(title), Ok(_)) = (
            category.secret(row),
            category.labels().get(row),
            &self.store,
        ) {
            self.entry = Some(EntryScreen::new(name, title, name.ends_with(PASSWORD)));
        }
    }

    /// OK on a Clear row removes its key and writes `secret <name> cleared` (D-277).
    fn clear(&self, category: Category, row: usize) {
        if let (Some(name), Ok(store)) = (category.cleared(row), &self.store) {
            match store.clear_secret(name) {
                Ok(()) => log::info(&format!("secret {name} cleared")),
                Err(error) => log::warn(&format!("secret {name}: {error}")),
            }
        }
    }

    /// Stores `value` as the secret `name` and writes `secret <name> stored`, or a warning
    /// (D-276); never the value.
    fn store_secret(&self, name: &str, value: &str) {
        let stored = match &self.store {
            Ok(store) => store
                .set_secret(name, value)
                .map_err(|error| error.to_string()),
            Err(error) => Err(error.clone()),
        };
        match stored {
            Ok(()) => log::info(&format!("secret {name} stored")),
            Err(error) => log::warn(&format!("secret {name}: {error}")),
        }
    }

    /// Moves the log level one step, back when `back`, applies and stores it, and writes
    /// `warning: log level <name>` (D-268, D-274).
    fn step_level(&self, back: bool) {
        let level = self.logging.level();
        let level = if back { level.previous() } else { level.next() };
        self.logging.set_level(level);
        if let Ok(store) = &self.store
            && let Err(error) = store.set_setting(LOG_LEVEL_SETTING, level.name())
        {
            log::warn(&format!("{LOG_LEVEL_SETTING}: {error}"));
        }
        log::warn(&format!("log level {}", level.name()));
    }

    /// Enables add-on `row` when it is disabled, else disables it, and writes `add-on <id>
    /// enabled|disabled` (D-289); with a database only. True when it changed.
    fn toggle_addon(&self, row: usize) -> bool {
        let (Some((id, _)), Ok(store)) = (self.addons.names().nth(row), &self.store) else {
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

    /// The mouse is over category `index` (D-251).
    pub fn hover_category(&mut self, index: i32) {
        if let (Some(focus), Ok(index)) = (&mut self.focus, usize::try_from(index)) {
            focus.hover_category(index);
        }
    }

    /// The mouse is over row `row` of the focused category (D-251).
    pub fn hover_row(&mut self, row: i32) {
        if let (Some(focus), Ok(row)) = (&mut self.focus, usize::try_from(row)) {
            focus.hover_row(row);
        }
    }

    /// Shows the screen on `window` when it is open and `listing` (the list would show),
    /// with its text-entry screen; when closed it leaves the text-entry screen to Home
    /// (D-342).
    pub fn show(&self, window: &Placeholder, listing: bool) {
        let focus = self.focus.as_ref().filter(|_| listing);
        window.set_settings_visible(focus.is_some());
        let Some(focus) = focus else {
            return;
        };
        window.set_entry_visible(self.entry.is_some());
        if let Some(entry) = &self.entry {
            entry.show(window);
        }
        let names: Vec<SharedString> = CATEGORIES
            .iter()
            .map(|category| category.name().into())
            .collect();
        let category = focus.category();
        let labels: Vec<String> = match category {
            Category::Addons => (self.addons.names())
                .map(|(_, name)| name.to_owned())
                .chain((0..self.stremio.len()).map(|row| self.stremio.label(row)))
                .collect(),
            category => category
                .labels()
                .iter()
                .map(|&label| label.to_owned())
                .collect(),
        };
        let rows: Vec<SettingsRow> = (labels.into_iter().enumerate())
            .map(|(row, label)| SettingsRow {
                label: label.into(),
                value: self.value(window, category, row).into(),
            })
            .collect();
        window.set_settings_categories(ModelRc::new(VecModel::from(names)));
        window.set_settings_category(index(focus.category_index()));
        window.set_settings_rows(ModelRc::new(VecModel::from(rows)));
        window.set_settings_in_rows(focus.row().is_some());
        window.set_settings_row(index(focus.row().unwrap_or_default()));
    }

    /// The value of row `row` of `category` (D-274).
    fn value(&self, window: &Placeholder, category: Category, row: usize) -> String {
        match (category, row) {
            (Category::Logging, _) => self.logging.level().name().to_owned(),
            (Category::Addons, row) => self.addon_value(row),
            (Category::About, 0) => {
                format!("{} ({})", env!("CARGO_PKG_VERSION"), env!("EGSOB_GIT_HASH"))
            }
            (Category::About, 1) => window.get_address().into(),
            (Category::About, 2) => match &self.store {
                Ok(store) => format!("ready (schema {})", store.schema_version()),
                Err(error) => error.clone(),
            },
            (Category::About, _) => match &self.store {
                Ok(store) if store.key_created() => "created".to_owned(),
                Ok(_) => "present".to_owned(),
                Err(_) => "unavailable".to_owned(),
            },
            (category, row) => category
                .secret(row)
                .map_or_else(String::new, |name| self.secret_value(name)),
        }
    }

    /// An add-on's row value (D-289): `enabled` or `disabled`; `unavailable` without a
    /// database, where every add-on is enabled; a Stremio row's value (D-332).
    fn addon_value(&self, row: usize) -> String {
        if let Some(row) = row.checked_sub(self.addons.names().count()) {
            return self.stremio.value(row);
        }
        let (Some((id, _)), Ok(store)) = (self.addons.names().nth(row), &self.store) else {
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

    /// A secret's row value (D-269, D-274): `not set`, or `set (…<last 4>)`; the password
    /// only `set`.
    fn secret_value(&self, name: &str) -> String {
        let Ok(store) = &self.store else {
            return "unavailable".to_owned();
        };
        match store.secret_status(name) {
            Ok(SecretStatus::NotSet) => "not set".to_owned(),
            Ok(SecretStatus::Set { .. }) if name.ends_with(PASSWORD) => "set".to_owned(),
            Ok(SecretStatus::Set { hint }) => format!("set (…{hint})"),
            Err(error) => {
                log::warn(&format!("secret {name}: {error}"));
                "unreadable".to_owned()
            }
        }
    }
}

/// `value` as a Slint index.
fn index(value: usize) -> i32 {
    i32::try_from(value).unwrap_or_default()
}
