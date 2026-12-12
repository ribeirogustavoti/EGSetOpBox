// SPDX-License-Identifier: GPL-3.0-only
//! The store of settings and secrets (Chat Master D-267).

use std::fs;
use std::io;
use std::path::PathBuf;

use egsob_core::{SecretStatus, Store};

fn temp_dir(name: &str) -> io::Result<PathBuf> {
    let dir = std::env::temp_dir().join(format!("egsob-store-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

#[test]
fn a_new_store_creates_the_database_and_the_key() {
    let dir = temp_dir("new").unwrap();
    let store = Store::open_in(&dir).unwrap();
    assert_eq!(store.schema_version(), 1);
    assert!(store.key_created());
    assert!(dir.join("egsob.db").exists());
    drop(store);
    assert!(!Store::open_in(&dir).unwrap().key_created());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn settings_and_secrets_survive_reopening() {
    let dir = temp_dir("reopen").unwrap();
    let store = Store::open_in(&dir).unwrap();
    store.set_setting("log.level", "debug").unwrap();
    store
        .set_secret("tmdb.api_key", "0123456789abcdef")
        .unwrap();
    drop(store);
    let store = Store::open_in(&dir).unwrap();
    assert_eq!(
        store.setting("log.level").unwrap().as_deref(),
        Some("debug")
    );
    assert_eq!(
        store.secret_status("tmdb.api_key").unwrap(),
        SecretStatus::Set {
            hint: "cdef".to_owned()
        }
    );
    store.clear_secret("tmdb.api_key").unwrap();
    assert_eq!(
        store.secret_status("tmdb.api_key").unwrap(),
        SecretStatus::NotSet
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_secret_left_by_a_lost_key_reads_as_not_set() {
    let dir = temp_dir("lost").unwrap();
    let store = Store::open_in(&dir).unwrap();
    store.set_secret("tmdb.api_key", "abc").unwrap();
    drop(store);
    fs::remove_file(dir.join("secret.key")).unwrap();
    let store = Store::open_in(&dir).unwrap();
    assert!(store.key_created());
    assert_eq!(
        store.secret_status("tmdb.api_key").unwrap(),
        SecretStatus::NotSet
    );
    fs::remove_dir_all(dir).unwrap();
}
