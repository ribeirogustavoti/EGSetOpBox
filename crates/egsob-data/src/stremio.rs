// SPDX-License-Identifier: GPL-3.0-only
//! The Stremio add-ons typed in Settings (Chat Master D-332, D-336): their manifest URL,
//! name, whether each is on, in the order they were added.

use rusqlite::params;

use crate::database::{Database, now};
use crate::error::DataError;

/// A stored Stremio add-on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StremioEntry {
    /// The row's id.
    pub id: i64,
    /// The manifest's URL.
    pub url: String,
    /// The add-on's name, from its manifest.
    pub name: String,
    /// Whether it is on.
    pub enabled: bool,
}

/// The `stremio_addons` table of `database`.
#[derive(Debug, Clone, Copy)]
pub struct StremioAddons<'a> {
    database: &'a Database,
}

impl<'a> StremioAddons<'a> {
    /// The Stremio add-ons of `database`.
    #[must_use]
    pub fn new(database: &'a Database) -> Self {
        Self { database }
    }

    /// Every stored add-on, in the order they were added.
    ///
    /// # Errors
    ///
    /// [`DataError::Sql`] when the table cannot be read.
    pub fn list(&self) -> Result<Vec<StremioEntry>, DataError> {
        let sql = |source| DataError::sql("read the stremio add-ons", source);
        let mut statement = self
            .database
            .connection
            .prepare("SELECT id, url, name, enabled FROM stremio_addons ORDER BY position, id")
            .map_err(sql)?;
        let rows = statement
            .query_map([], |row| {
                Ok(StremioEntry {
                    id: row.get(0)?,
                    url: row.get(1)?,
                    name: row.get(2)?,
                    enabled: row.get(3)?,
                })
            })
            .map_err(sql)?;
        rows.collect::<Result<_, _>>().map_err(sql)
    }

    /// Stores the add-on at `url` named `name`, on and last; a known `url` gets the new name
    /// and keeps its place and its flag.
    ///
    /// # Errors
    ///
    /// [`DataError::Sql`] when it cannot be written.
    pub fn add(&self, url: &str, name: &str) -> Result<(), DataError> {
        self.database
            .connection
            .execute(
                "INSERT INTO stremio_addons (url, name, enabled, position, added_at)
                 VALUES (?1, ?2, 1,
                         (SELECT COALESCE(MAX(position), 0) + 1 FROM stremio_addons), ?3)
                 ON CONFLICT (url) DO UPDATE SET name = ?2",
                params![url, name, now()],
            )
            .map_err(|source| DataError::sql(format!("store the stremio add-on {name}"), source))?;
        Ok(())
    }

    /// Turns the add-on `id` on or off; nothing happens when there is none.
    ///
    /// # Errors
    ///
    /// [`DataError::Sql`] when it cannot be written.
    pub fn set_enabled(&self, id: i64, enabled: bool) -> Result<(), DataError> {
        self.database
            .connection
            .execute(
                "UPDATE stremio_addons SET enabled = ?2 WHERE id = ?1",
                params![id, enabled],
            )
            .map_err(|source| DataError::sql(format!("write the stremio add-on {id}"), source))?;
        Ok(())
    }

    /// Removes the add-on `id`; nothing happens when there is none.
    ///
    /// # Errors
    ///
    /// [`DataError::Sql`] when it cannot be written.
    pub fn remove(&self, id: i64) -> Result<(), DataError> {
        self.database
            .connection
            .execute("DELETE FROM stremio_addons WHERE id = ?1", [id])
            .map_err(|source| DataError::sql(format!("remove the stremio add-on {id}"), source))?;
        Ok(())
    }
}
