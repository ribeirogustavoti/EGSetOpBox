// SPDX-License-Identifier: GPL-3.0-only
//! The Stremio add-ons (Chat Master D-332, D-336, D-483): their manifest URL, name, whether
//! each is on and whether it came from the Stremio account; the account's first, then the
//! box's, each in its order.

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
    /// Whether it came from the Stremio account.
    pub from_account: bool,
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

    /// Every stored add-on but the hidden ones: the account's in the account's order, then
    /// the box's in the order they were added.
    ///
    /// # Errors
    ///
    /// [`DataError::Sql`] when the table cannot be read.
    pub fn list(&self) -> Result<Vec<StremioEntry>, DataError> {
        let sql = |source| DataError::sql("read the stremio add-ons", source);
        let mut statement = self
            .database
            .connection
            .prepare(
                "SELECT id, url, name, enabled, from_account FROM stremio_addons
                 WHERE hidden = 0 ORDER BY from_account DESC, position, id",
            )
            .map_err(sql)?;
        let rows = statement
            .query_map([], |row| {
                Ok(StremioEntry {
                    id: row.get(0)?,
                    url: row.get(1)?,
                    name: row.get(2)?,
                    enabled: row.get(3)?,
                    from_account: row.get(4)?,
                })
            })
            .map_err(sql)?;
        rows.collect::<Result<_, _>>().map_err(sql)
    }

    /// Stores the add-on at `url` named `name`, on and last; a known `url` gets the new name,
    /// is shown again when it was hidden, and keeps its place and its flags.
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
                 ON CONFLICT (url) DO UPDATE SET name = ?2, hidden = 0",
                params![url, name, now()],
            )
            .map_err(|source| DataError::sql(format!("store the stremio add-on {name}"), source))?;
        Ok(())
    }

    /// Makes the account's add-ons those of `addons` (URL and name, in the account's order):
    /// a new URL is stored on, a known one (the box's too) becomes the account's and keeps
    /// its flag and whether it is hidden, and the account's others are removed (D-483).
    ///
    /// # Errors
    ///
    /// [`DataError::Sql`] when it cannot be written; nothing changes then.
    pub fn mirror(&self, addons: &[(&str, &str)]) -> Result<(), DataError> {
        let sql = |source| DataError::sql("store the stremio account's add-ons", source);
        let transaction = self
            .database
            .connection
            .unchecked_transaction()
            .map_err(sql)?;
        transaction
            .execute(
                "UPDATE stremio_addons SET from_account = 2 WHERE from_account = 1",
                [],
            )
            .map_err(sql)?;
        for (position, (url, name)) in (1_i64..).zip(addons) {
            transaction
                .execute(
                    "INSERT INTO stremio_addons
                         (url, name, enabled, position, added_at, from_account)
                     VALUES (?1, ?2, 1, ?3, ?4, 1)
                     ON CONFLICT (url) DO UPDATE
                         SET name = ?2, position = ?3, from_account = 1",
                    params![url, name, position, now()],
                )
                .map_err(sql)?;
        }
        (transaction.execute("DELETE FROM stremio_addons WHERE from_account = 2", []))
            .map_err(sql)?;
        transaction.commit().map_err(sql)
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

    /// Removes the add-on `id`, or hides it when it came from the account (D-483); nothing
    /// happens when there is none.
    ///
    /// # Errors
    ///
    /// [`DataError::Sql`] when it cannot be written.
    pub fn remove(&self, id: i64) -> Result<(), DataError> {
        let sql = |source| DataError::sql(format!("remove the stremio add-on {id}"), source);
        let connection = &self.database.connection;
        (connection.execute(
            "UPDATE stremio_addons SET hidden = 1 WHERE id = ?1 AND from_account = 1",
            [id],
        ))
        .map_err(sql)?;
        (connection.execute(
            "DELETE FROM stremio_addons WHERE id = ?1 AND from_account = 0",
            [id],
        ))
        .map_err(sql)?;
        Ok(())
    }
}
