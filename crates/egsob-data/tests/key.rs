// SPDX-License-Identifier: GPL-3.0-only
//! The key file (Chat Master D-265).

use std::fs;
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use egsob_data::{DataError, KEY_LEN, KeyOrigin, SecretKey, random_id};

fn temp_dir(name: &str) -> io::Result<PathBuf> {
    let dir = std::env::temp_dir().join(format!("egsob-key-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

#[test]
fn a_missing_key_is_created_with_mode_600() {
    let dir = temp_dir("create").unwrap();
    let path = dir.join("secret.key");
    let (_, origin) = SecretKey::load_or_create(&path).unwrap();
    assert_eq!(origin, KeyOrigin::Created);
    let metadata = fs::metadata(&path).unwrap();
    assert_eq!(metadata.len(), KEY_LEN as u64);
    assert_eq!(metadata.permissions().mode() & 0o777, 0o600);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn an_existing_key_is_read_back() {
    let dir = temp_dir("read").unwrap();
    let path = dir.join("secret.key");
    let (created, _) = SecretKey::load_or_create(&path).unwrap();
    let (read, origin) = SecretKey::load_or_create(&path).unwrap();
    assert_eq!(origin, KeyOrigin::Present);
    assert_eq!(read, created);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_key_of_the_wrong_size_is_refused_and_kept() {
    let dir = temp_dir("size").unwrap();
    let path = dir.join("secret.key");
    fs::write(&path, b"short").unwrap();
    let result = SecretKey::load_or_create(&path);
    assert!(matches!(result, Err(DataError::BadKey { len: 5, .. })));
    assert_eq!(fs::read(&path).unwrap(), b"short");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_key_in_a_missing_directory_is_an_io_error() {
    let dir = temp_dir("missing").unwrap();
    let path = dir.join("no-such-dir").join("secret.key");
    assert!(matches!(
        SecretKey::load_or_create(&path),
        Err(DataError::Io { .. })
    ));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn an_id_is_32_hexadecimal_digits_and_each_one_differs() {
    let (first, second) = (random_id().unwrap(), random_id().unwrap());
    assert_eq!(first.len(), 32);
    assert!(first.bytes().all(|byte| byte.is_ascii_hexdigit()));
    assert_ne!(first, second);
}
