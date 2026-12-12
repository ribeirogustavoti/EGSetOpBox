// SPDX-License-Identifier: GPL-3.0-only
//! Encrypted secrets (Chat Master D-266).

use std::fs;
use std::io;
use std::path::PathBuf;

use egsob_data::{Database, Secret, SecretKey, Secrets};

fn temp_dir(name: &str) -> io::Result<PathBuf> {
    let dir = std::env::temp_dir().join(format!("egsob-secrets-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// A new key in `dir`, in the file `name`.
fn key(dir: &std::path::Path, name: &str) -> Result<SecretKey, egsob_data::DataError> {
    SecretKey::load_or_create(&dir.join(name)).map(|(key, _)| key)
}

#[test]
fn a_stored_secret_reads_back_and_can_be_replaced_and_cleared() {
    let dir = temp_dir("roundtrip").unwrap();
    let database = Database::open_in_memory().unwrap();
    let key = key(&dir, "secret.key").unwrap();
    let secrets = Secrets::new(&database, &key);
    assert_eq!(secrets.get("tmdb.api_key").unwrap(), Secret::NotSet);
    secrets.set("tmdb.api_key", "first").unwrap();
    secrets.set("tmdb.api_key", "second").unwrap();
    assert_eq!(
        secrets.get("tmdb.api_key").unwrap(),
        Secret::Set("second".to_owned())
    );
    secrets.clear("tmdb.api_key").unwrap();
    assert_eq!(secrets.get("tmdb.api_key").unwrap(), Secret::NotSet);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_database_never_holds_the_plain_value() {
    let dir = temp_dir("plain").unwrap();
    let path = dir.join("egsob.db");
    let database = Database::open(&path).unwrap();
    let key = key(&dir, "secret.key").unwrap();
    Secrets::new(&database, &key)
        .set("tmdb.api_key", "plain-value-1234")
        .unwrap();
    drop(database);
    let file = fs::read(&path).unwrap();
    let wal = fs::read(dir.join("egsob.db-wal")).unwrap_or_default();
    for bytes in [file, wal] {
        assert!(
            !bytes
                .windows(16)
                .any(|window| window == b"plain-value-1234")
        );
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_secret_from_another_key_is_removed() {
    let dir = temp_dir("other-key").unwrap();
    let database = Database::open_in_memory().unwrap();
    let old = key(&dir, "old.key").unwrap();
    let new = key(&dir, "new.key").unwrap();
    Secrets::new(&database, &old)
        .set("tmdb.api_key", "value")
        .unwrap();
    let secrets = Secrets::new(&database, &new);
    assert_eq!(secrets.get("tmdb.api_key").unwrap(), Secret::Removed);
    assert_eq!(secrets.get("tmdb.api_key").unwrap(), Secret::NotSet);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_value_moved_to_another_name_does_not_decrypt() {
    let dir = temp_dir("moved").unwrap();
    let path = dir.join("egsob.db");
    let database = Database::open(&path).unwrap();
    let key = key(&dir, "secret.key").unwrap();
    Secrets::new(&database, &key)
        .set("opensubtitles.password", "value")
        .unwrap();
    let connection = rusqlite::Connection::open(&path).unwrap();
    connection
        .execute(
            "UPDATE secrets SET name = 'tmdb.api_key' WHERE name = 'opensubtitles.password'",
            [],
        )
        .unwrap();
    let secrets = Secrets::new(&database, &key);
    assert_eq!(secrets.get("tmdb.api_key").unwrap(), Secret::Removed);
    fs::remove_dir_all(dir).unwrap();
}
