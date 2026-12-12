// SPDX-License-Identifier: GPL-3.0-only
//! Plain settings in the database (Chat Master D-263), as text keyed by name, e.g.
//! `log.level`.

use rusqlite::{OptionalExtension, params};

use crate::database::Database;
use crate::error::DataError;

/// The settings of `database`.
#[derive(Debug, Clone, Copy)]
pub struct Settings<'a> {
    database: &'a Database,
}

impl<'a> Settings<'a> {
    /// The settings of `database`.
    #[must_use]
    pub fn new(database: &'a Database) -> Self {
        Self { database }
    }

    /// The value of `key`, or `None` when it is not set.
    ///
    /// # Errors
    ///
    /// [`DataError::Sql`] when it cannot be read.
    pub fn get(&self, key: &str) -> Result<Option<String>, DataError> {
        self.database
            .connection
            .query_row("SELECT value FROM settings WHERE key = ?1", [key], |row| {
                row.get(0)
            })
            .optional()
            .map_err(|source| DataError::sql(format!("read the setting {key}"), source))
    }

    /// Sets `key` to `value`, replacing any earlier value.
    ///
    /// # Errors
    ///
    /// [`DataError::Sql`] when it cannot be written.
    pub fn set(&self, key: &str, value: &str) -> Result<(), DataError> {
        self.database
            .connection
            .execute(
                "INSERT INTO settings (key, value) VALUES (?1, ?2)
                 ON CONFLICT (key) DO UPDATE SET value = ?2",
                params![key, value],
            )
            .map_err(|source| DataError::sql(format!("write the setting {key}"), source))?;
        Ok(())
    }

    /// Removes `key`, so it reads as not set; nothing happens when it is not set.
    ///
    /// # Errors
    ///
    /// [`DataError::Sql`] when it cannot be deleted.
    pub fn remove(&self, key: &str) -> Result<(), DataError> {
        self.database
            .connection
            .execute("DELETE FROM settings WHERE key = ?1", [key])
            .map_err(|source| DataError::sql(format!("remove the setting {key}"), source))?;
        Ok(())
    }
}
