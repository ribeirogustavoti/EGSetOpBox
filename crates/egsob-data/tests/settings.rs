// SPDX-License-Identifier: GPL-3.0-only
//! Plain settings (Chat Master D-263).

use std::fs;

use egsob_data::{Database, Settings};

#[test]
fn a_setting_is_unset_then_set_replaced_and_removed() {
    let database = Database::open_in_memory().unwrap();
    let settings = Settings::new(&database);
    assert_eq!(settings.get("log.level").unwrap(), None);
    settings.set("log.level", "debug").unwrap();
    settings.set("log.level", "warn").unwrap();
    assert_eq!(settings.get("log.level").unwrap().as_deref(), Some("warn"));
    settings.remove("log.level").unwrap();
    assert_eq!(settings.get("log.level").unwrap(), None);
}

#[test]
fn a_setting_survives_reopening_the_database() {
    let dir = std::env::temp_dir().join(format!("egsob-settings-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("egsob.db");
    Settings::new(&Database::open(&path).unwrap())
        .set("log.level", "debug")
        .unwrap();
    let database = Database::open(&path).unwrap();
    assert_eq!(
        Settings::new(&database)
            .get("log.level")
            .unwrap()
            .as_deref(),
        Some("debug")
    );
    fs::remove_dir_all(dir).unwrap();
}
