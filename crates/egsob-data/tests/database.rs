// SPDX-License-Identifier: GPL-3.0-only
//! Opening the database and its migrations (Chat Master D-263, D-264, D-336, D-483).

use std::fs;
use std::io;
use std::path::PathBuf;

use egsob_data::{DataError, Database};

/// A fresh directory for one test, removed when dropped.
struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> io::Result<Self> {
        let path = std::env::temp_dir().join(format!("egsob-data-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path)?;
        Ok(Self(path))
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_new_database_gets_schema_3() {
    let database = Database::open_in_memory().unwrap();
    assert_eq!(database.schema_version().unwrap(), 3);
}

#[test]
fn opening_again_applies_nothing_twice() {
    let dir = TempDir::new("again").unwrap();
    let path = dir.0.join("egsob.db");
    drop(Database::open(&path).unwrap());
    let database = Database::open(&path).unwrap();
    assert_eq!(database.schema_version().unwrap(), 3);
    let connection = rusqlite::Connection::open(&path).unwrap();
    let rows: u32 = connection
        .query_row("SELECT COUNT(*) FROM schema_migrations", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(rows, 3);
}

#[test]
fn the_schema_has_every_table() {
    let dir = TempDir::new("tables").unwrap();
    let path = dir.0.join("egsob.db");
    drop(Database::open(&path).unwrap());
    let connection = rusqlite::Connection::open(&path).unwrap();
    let mut statement = connection
        .prepare("SELECT name FROM sqlite_schema WHERE type = 'table' ORDER BY name")
        .unwrap();
    let tables: Vec<String> = statement
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    let expected = [
        "addons",
        "channels",
        "epg_programmes",
        "groups",
        "history",
        "remote_tokens",
        "schema_migrations",
        "secrets",
        "settings",
        "stremio_addons",
        "watch_progress",
    ];
    assert_eq!(tables, expected);
}

#[test]
fn schema_2_adds_the_continue_watching_columns() {
    let dir = TempDir::new("progress").unwrap();
    let path = dir.0.join("egsob.db");
    drop(Database::open(&path).unwrap());
    let connection = rusqlite::Connection::open(&path).unwrap();
    let mut statement = connection
        .prepare("SELECT name FROM pragma_table_info('watch_progress') ORDER BY cid")
        .unwrap();
    let columns: Vec<String> = statement
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    let expected = [
        "media_id",
        "position_s",
        "duration_s",
        "updated_at",
        "kind",
        "title",
        "poster_url",
        "tmdb_id",
    ];
    assert_eq!(columns, expected);
}

#[test]
fn a_database_from_a_newer_egsob_is_refused() {
    let dir = TempDir::new("newer").unwrap();
    let path = dir.0.join("egsob.db");
    drop(Database::open(&path).unwrap());
    let connection = rusqlite::Connection::open(&path).unwrap();
    connection
        .execute(
            "INSERT INTO schema_migrations (version, applied_at) VALUES (99, 0)",
            [],
        )
        .unwrap();
    drop(connection);
    assert!(matches!(
        Database::open(&path),
        Err(DataError::TooNew {
            found: 99,
            known: 3
        })
    ));
}

#[test]
fn a_file_that_cannot_be_opened_is_an_open_error() {
    let dir = TempDir::new("missing").unwrap();
    let path = dir.0.join("no-such-dir").join("egsob.db");
    assert!(matches!(Database::open(&path), Err(DataError::Open { .. })));
}
