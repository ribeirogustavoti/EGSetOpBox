// SPDX-License-Identifier: GPL-3.0-only
//! Where a movie or an episode was left (Chat Master D-335, D-336), with what the Continue
//! watching row shows of its title, and the titles watched to their end.

use rusqlite::{OptionalExtension, params};

use crate::database::Database;
use crate::error::DataError;

/// Where a movie or an episode was left.
#[derive(Debug, Clone, PartialEq)]
pub struct ProgressEntry {
    /// `movie:<id>` or `series:<id>:<season>:<episode>`.
    pub media_id: String,
    /// The position, in seconds.
    pub position_s: f64,
    /// The duration, in seconds, when known.
    pub duration_s: Option<f64>,
    /// When it was saved, in seconds since 1970.
    pub updated_at: i64,
    /// `movie` or `series`.
    pub kind: String,
    /// The movie's or the series' title.
    pub title: String,
    /// The poster's URL.
    pub poster_url: Option<String>,
    /// TMDB's id; 0 for a title of a Stremio add-on.
    pub tmdb_id: u64,
}

/// The `watch_progress` and `history` tables of `database`.
#[derive(Debug, Clone, Copy)]
pub struct Progress<'a> {
    database: &'a Database,
}

impl<'a> Progress<'a> {
    /// The progress of `database`.
    #[must_use]
    pub fn new(database: &'a Database) -> Self {
        Self { database }
    }

    /// Saves `entry`, replacing the one of its media id.
    ///
    /// # Errors
    ///
    /// [`DataError::Sql`] when it cannot be written.
    pub fn save(&self, entry: &ProgressEntry) -> Result<(), DataError> {
        let tmdb_id = i64::try_from(entry.tmdb_id).unwrap_or_default();
        self.database
            .connection
            .execute(
                "INSERT INTO watch_progress
                     (media_id, position_s, duration_s, updated_at, kind, title, poster_url,
                      tmdb_id)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
                 ON CONFLICT (media_id) DO UPDATE SET position_s = ?2, duration_s = ?3,
                     updated_at = ?4, kind = ?5, title = ?6, poster_url = ?7, tmdb_id = ?8",
                params![
                    entry.media_id,
                    entry.position_s,
                    entry.duration_s,
                    entry.updated_at,
                    entry.kind,
                    entry.title,
                    entry.poster_url,
                    tmdb_id,
                ],
            )
            .map_err(|source| DataError::sql(format!("save {}", entry.media_id), source))?;
        Ok(())
    }

    /// The entry of `media_id`, if one is saved.
    ///
    /// # Errors
    ///
    /// [`DataError::Sql`] when it cannot be read.
    pub fn get(&self, media_id: &str) -> Result<Option<ProgressEntry>, DataError> {
        self.query("WHERE media_id = ?1", params![media_id])
            .map(|mut entries| entries.pop())
    }

    /// The `limit` entries saved last, most recent first.
    ///
    /// # Errors
    ///
    /// [`DataError::Sql`] when it cannot be read.
    pub fn recent(&self, limit: usize) -> Result<Vec<ProgressEntry>, DataError> {
        let limit = i64::try_from(limit).unwrap_or(i64::MAX);
        self.query(
            "ORDER BY updated_at DESC, rowid DESC LIMIT ?1",
            params![limit],
        )
    }

    /// Removes the entry of `media_id` and adds `title` to the history, watched at `at`.
    ///
    /// # Errors
    ///
    /// [`DataError::Sql`] when it cannot be written.
    pub fn watched(&self, media_id: &str, title: &str, at: i64) -> Result<(), DataError> {
        let sql = |source| DataError::sql(format!("mark {media_id} watched"), source);
        let connection = &self.database.connection;
        (connection.execute("DELETE FROM watch_progress WHERE media_id = ?1", [media_id]))
            .map_err(sql)?;
        connection
            .execute(
                "INSERT INTO history (media_id, title, watched_at) VALUES (?1, ?2, ?3)",
                params![media_id, title, at],
            )
            .map_err(sql)?;
        Ok(())
    }

    /// How many times `media_id` was watched to its end.
    ///
    /// # Errors
    ///
    /// [`DataError::Sql`] when it cannot be read.
    pub fn times_watched(&self, media_id: &str) -> Result<u32, DataError> {
        self.database
            .connection
            .query_row(
                "SELECT COUNT(*) FROM history WHERE media_id = ?1",
                [media_id],
                |row| row.get(0),
            )
            .optional()
            .map(Option::unwrap_or_default)
            .map_err(|source| DataError::sql(format!("read the history of {media_id}"), source))
    }

    /// The entries of `filter` (a SQL `WHERE` or `ORDER BY` clause) with `values`.
    fn query(
        self,
        filter: &str,
        values: impl rusqlite::Params,
    ) -> Result<Vec<ProgressEntry>, DataError> {
        let sql = |source| DataError::sql("read the watch progress", source);
        let mut statement = self
            .database
            .connection
            .prepare(&format!(
                "SELECT media_id, position_s, duration_s, updated_at, COALESCE(kind, ''),
                        COALESCE(title, ''), poster_url, COALESCE(tmdb_id, 0)
                 FROM watch_progress {filter}"
            ))
            .map_err(sql)?;
        let rows = statement
            .query_map(values, |row| {
                Ok(ProgressEntry {
                    media_id: row.get(0)?,
                    position_s: row.get(1)?,
                    duration_s: row.get(2)?,
                    updated_at: row.get(3)?,
                    kind: row.get(4)?,
                    title: row.get(5)?,
                    poster_url: row.get(6)?,
                    tmdb_id: u64::try_from(row.get::<_, i64>(7)?).unwrap_or_default(),
                })
            })
            .map_err(sql)?;
        rows.collect::<Result<_, _>>().map_err(sql)
    }
}
