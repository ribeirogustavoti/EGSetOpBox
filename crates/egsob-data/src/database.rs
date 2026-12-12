// SPDX-License-Identifier: GPL-3.0-only
//! The SQLite database and its migrations (Chat Master D-21, D-263).

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{Connection, OptionalExtension, params};

use crate::error::DataError;

/// The schema migrations, in order: entry `n` brings the schema to version `n + 1`.
const MIGRATIONS: &[&str] = &[];

/// Records which migrations have been applied (D-263).
const MIGRATIONS_TABLE: &str = "CREATE TABLE IF NOT EXISTS schema_migrations (
    version INTEGER PRIMARY KEY,
    applied_at INTEGER NOT NULL
)";

/// An open database with its schema up to date.
#[derive(Debug)]
pub struct Database {
    pub(crate) connection: Connection,
}

impl Database {
    /// Opens or creates the database at `path` and applies the pending migrations.
    ///
    /// # Errors
    ///
    /// [`DataError::Open`] when the file cannot be opened, [`DataError::TooNew`] when a newer
    /// egsob wrote it, [`DataError::Sql`] when a setting or a migration fails.
    pub fn open(path: &Path) -> Result<Self, DataError> {
        let connection = Connection::open(path).map_err(|source| DataError::Open {
            path: path.to_owned(),
            source,
        })?;
        Self::prepare(connection)
    }

    /// Opens a new database in memory, with the schema applied (for tests).
    ///
    /// # Errors
    ///
    /// As [`Database::open`].
    pub fn open_in_memory() -> Result<Self, DataError> {
        let connection = Connection::open_in_memory()
            .map_err(|source| DataError::sql("open a database in memory", source))?;
        Self::prepare(connection)
    }

    /// The schema version: the number of migrations applied.
    ///
    /// # Errors
    ///
    /// [`DataError::Sql`] when the version cannot be read.
    pub fn schema_version(&self) -> Result<u32, DataError> {
        version(&self.connection)
    }

    fn prepare(mut connection: Connection) -> Result<Self, DataError> {
        connection
            .execute_batch(
                "PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL; PRAGMA busy_timeout = 5000;",
            )
            .map_err(|source| DataError::sql("set the database options", source))?;
        migrate(&mut connection)?;
        Ok(Self { connection })
    }
}

/// Applies the migrations past the recorded version, each in its own transaction.
fn migrate(connection: &mut Connection) -> Result<(), DataError> {
    connection
        .execute_batch(MIGRATIONS_TABLE)
        .map_err(|source| DataError::sql("create schema_migrations", source))?;
    let known = u32::try_from(MIGRATIONS.len()).unwrap_or(u32::MAX);
    let found = version(connection)?;
    if found > known {
        return Err(DataError::TooNew { found, known });
    }
    for (sql, number) in MIGRATIONS
        .iter()
        .zip(1_u32..)
        .filter(|(_, number)| *number > found)
    {
        let action = format!("apply migration {number}");
        let transaction = connection
            .transaction()
            .map_err(|source| DataError::sql(&action, source))?;
        transaction
            .execute_batch(sql)
            .and_then(|()| {
                transaction.execute(
                    "INSERT INTO schema_migrations (version, applied_at) VALUES (?1, ?2)",
                    params![number, now()],
                )
            })
            .and_then(|_| transaction.commit())
            .map_err(|source| DataError::sql(&action, source))?;
    }
    Ok(())
}

/// The highest applied migration, 0 when none.
fn version(connection: &Connection) -> Result<u32, DataError> {
    connection
        .query_row("SELECT MAX(version) FROM schema_migrations", [], |row| {
            row.get::<_, Option<u32>>(0)
        })
        .optional()
        .map(|version| version.flatten().unwrap_or(0))
        .map_err(|source| DataError::sql("read the schema version", source))
}

/// Unix time in seconds.
pub(crate) fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| {
            i64::try_from(elapsed.as_secs()).unwrap_or(i64::MAX)
        })
}
