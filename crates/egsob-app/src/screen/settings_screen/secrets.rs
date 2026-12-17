// SPDX-License-Identifier: GPL-3.0-only
//! The settings' secrets and log level: editing, clearing and storing a secret, its row's
//! value, and the log level's steps (Chat Master D-268, D-269, D-270, D-274, D-276, D-277).

use egsob_core::{SecretStatus, log};

use super::{PASSWORD, SettingsScreen};
use crate::logging::LOG_LEVEL_SETTING;
use crate::screen::entry_screen::EntryScreen;
use crate::screen::settings::Category;

impl SettingsScreen {
    /// OK on a secret's row opens the text-entry screen for it, with a database (D-270).
    pub(super) fn edit(&mut self, category: Category, row: usize) {
        if let (Some(name), Some(title), Ok(_)) = (
            category.secret(row),
            category.labels().get(row),
            &self.store,
        ) {
            self.entry = Some(EntryScreen::new(name, *title, name.ends_with(PASSWORD)));
        }
    }

    /// OK on a Clear row removes its key and writes `secret <name> cleared` (D-277).
    pub(super) fn clear(&self, category: Category, row: usize) {
        if let (Some(name), Ok(store)) = (category.cleared(row), &self.store) {
            match store.clear_secret(name) {
                Ok(()) => log::info(&format!("secret {name} cleared")),
                Err(error) => log::warn(&format!("secret {name}: {error}")),
            }
        }
    }

    /// Stores `value` as the secret `name` and writes `secret <name> stored`, or a warning
    /// (D-276); never the value.
    pub(super) fn store_secret(&self, name: &str, value: &str) {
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
    pub(super) fn step_level(&self, back: bool) {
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

    /// A secret's row value (D-269, D-274): `not set`, or `set (…<last 4>)`; the password
    /// only `set`.
    pub(super) fn secret_value(&self, name: &str) -> String {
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
