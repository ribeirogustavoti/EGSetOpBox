// SPDX-License-Identifier: GPL-3.0-only
//! The database's upkeep (Chat Master D-510): old guide programmes, resume positions and
//! history entries go, and the file is compacted.

use crate::database::Database;
use crate::error::DataError;

/// The rows [`Database::prune`] removed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Pruned {
    /// Guide programmes.
    pub programmes: usize,
    /// Resume positions.
    pub positions: usize,
    /// History entries.
    pub history: usize,
}

impl Database {
    /// Removes the guide programmes that ended before `ended_before`, and the resume
    /// positions saved and the history entries watched before `played_before` (Unix seconds),
    /// in one transaction.
    ///
    /// # Errors
    ///
    /// [`DataError::Sql`] when a table cannot be written; nothing changes then.
    pub fn prune(&self, ended_before: i64, played_before: i64) -> Result<Pruned, DataError> {
        let sql = |source| DataError::sql("prune the database", source);
        let transaction = self.connection.unchecked_transaction().map_err(sql)?;
        let pruned = Pruned {
            programmes: transaction
                .execute("DELETE FROM epg_programmes WHERE stop < ?1", [ended_before])
                .map_err(sql)?,
            positions: transaction
                .execute(
                    "DELETE FROM watch_progress WHERE updated_at < ?1",
                    [played_before],
                )
                .map_err(sql)?,
            history: transaction
                .execute("DELETE FROM history WHERE watched_at < ?1", [played_before])
                .map_err(sql)?,
        };
        transaction.commit().map_err(sql)?;
        Ok(pruned)
    }

    /// Writes the WAL file into the database, empties it, and compacts the database.
    ///
    /// # Errors
    ///
    /// [`DataError::Sql`] when another connection holds the database.
    pub fn compact(&self) -> Result<(), DataError> {
        self.connection
            .execute_batch("PRAGMA wal_checkpoint(TRUNCATE); VACUUM;")
            .map_err(|source| DataError::sql("compact the database", source))
    }
}
