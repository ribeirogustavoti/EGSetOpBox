// SPDX-License-Identifier: GPL-3.0-only
//! The installed add-ons and whether each is enabled (Chat Master D-264, D-286): the
//! `addons` table follows the add-ons the image ships.

use rusqlite::{OptionalExtension, params};

use crate::database::{Database, now};
use crate::error::DataError;

/// An add-on the image ships, as the table records it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AddonEntry<'s> {
    /// The add-on's id, e.g. `test.hls`.
    pub id: &'s str,
    /// Its name.
    pub name: &'s str,
    /// Its version.
    pub version: &'s str,
}

/// The `addons` table of `database`.
#[derive(Debug, Clone, Copy)]
pub struct Addons<'a> {
    database: &'a Database,
}

impl<'a> Addons<'a> {
    /// The add-ons of `database`.
    #[must_use]
    pub fn new(database: &'a Database) -> Self {
        Self { database }
    }

    /// Makes the table match `shipped`, in one transaction: a new add-on is added enabled,
    /// a known one gets its name and version and keeps its enabled flag, and add-ons no
    /// longer shipped are removed.
    ///
    /// # Errors
    ///
    /// [`DataError::Sql`] when the table cannot be read or written.
    pub fn sync(&self, shipped: &[AddonEntry<'_>]) -> Result<(), DataError> {
        let sql = |source| DataError::sql("sync the add-ons", source);
        let transaction = self
            .database
            .connection
            .unchecked_transaction()
            .map_err(sql)?;
        for addon in shipped {
            transaction
                .execute(
                    "INSERT INTO addons (id, name, version, enabled, installed_at)
                     VALUES (?1, ?2, ?3, 1, ?4)
                     ON CONFLICT (id) DO UPDATE SET name = ?2, version = ?3",
                    params![addon.id, addon.name, addon.version, now()],
                )
                .map_err(sql)?;
        }
        let known: Vec<String> = transaction
            .prepare("SELECT id FROM addons")
            .and_then(|mut statement| {
                statement
                    .query_map([], |row| row.get(0))?
                    .collect::<Result<_, _>>()
            })
            .map_err(sql)?;
        for id in known
            .iter()
            .filter(|id| !shipped.iter().any(|a| a.id == *id))
        {
            transaction
                .execute("DELETE FROM addons WHERE id = ?1", [id])
                .map_err(sql)?;
        }
        transaction.commit().map_err(sql)
    }

    /// Whether the add-on `id` is enabled; `None` when the table does not know it.
    ///
    /// # Errors
    ///
    /// [`DataError::Sql`] when it cannot be read.
    pub fn enabled(&self, id: &str) -> Result<Option<bool>, DataError> {
        self.database
            .connection
            .query_row("SELECT enabled FROM addons WHERE id = ?1", [id], |row| {
                row.get(0)
            })
            .optional()
            .map_err(|source| DataError::sql(format!("read the add-on {id}"), source))
    }

    /// Enables or disables the add-on `id`; nothing happens when the table does not know it.
    ///
    /// # Errors
    ///
    /// [`DataError::Sql`] when it cannot be written.
    pub fn set_enabled(&self, id: &str, enabled: bool) -> Result<(), DataError> {
        self.database
            .connection
            .execute(
                "UPDATE addons SET enabled = ?2 WHERE id = ?1",
                params![id, enabled],
            )
            .map_err(|source| DataError::sql(format!("write the add-on {id}"), source))?;
        Ok(())
    }
}
