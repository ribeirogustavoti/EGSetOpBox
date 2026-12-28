// SPDX-License-Identifier: GPL-3.0-only

use std::fs;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use super::files::clean;
use super::{Freed, files_line, maintain_database, size_text};
use crate::store::Store;

/// A fresh folder under the temp directory.
fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("egsob-maint-{name}-{}", std::process::id()));
    fs::remove_dir_all(&dir).ok();
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// Writes `len` bytes at `path`, last used `days` ago.
fn file(path: &PathBuf, len: usize, days: u64) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, vec![0_u8; len]).unwrap();
    let when = SystemTime::now() - Duration::from_hours(days * 24);
    let handle = fs::File::options().write(true).open(path).unwrap();
    handle
        .set_times(fs::FileTimes::new().set_accessed(when).set_modified(when))
        .unwrap();
}

#[test]
fn old_caches_and_copies_go_and_new_ones_stay() {
    let state = folder("state");
    let programs = folder("bin-none");
    file(&state.join(".cache/deno/old.bin"), 100, 40);
    file(&state.join(".cache/deno/new.bin"), 7, 2);
    file(&state.join(".cache/mesa/old.bin"), 50, 31);
    file(&state.join("addons-previous/rtp/manifest.toml"), 20, 3);
    let freed = clean(
        &state,
        &programs,
        SystemTime::now() + Duration::from_hours(48),
    );
    assert_eq!(freed.caches, 150);
    assert!(state.join(".cache/deno/new.bin").exists());
    assert!(!state.join(".cache/mesa").exists());
    assert_eq!(freed.copies, 20);
    assert!(!state.join("addons-previous/rtp").exists());
    fs::remove_dir_all(&state).unwrap();
}

#[test]
fn only_the_newest_kept_program_stays() {
    let state = folder("state-p");
    let programs = folder("bin");
    file(&programs.join("egsob"), 9, 0);
    file(&programs.join("egsob-0.9.0-920895f"), 30, 9);
    file(&programs.join("egsob-0.10.0-f469c2b"), 20, 5);
    file(&programs.join("egsob-0.11.0-45e1c02"), 10, 1);
    file(&programs.join("egsob-tools"), 5, 30);
    let freed = clean(&state, &programs, SystemTime::now());
    assert_eq!(freed.programs, 50);
    assert!(programs.join("egsob").exists());
    assert!(programs.join("egsob-0.11.0-45e1c02").exists());
    assert!(programs.join("egsob-tools").exists());
    assert!(!programs.join("egsob-0.9.0-920895f").exists());
    fs::remove_dir_all(&state).unwrap();
    fs::remove_dir_all(&programs).unwrap();
}

#[test]
fn the_files_line_names_each_kind() {
    let freed = Freed {
        caches: 2_500_000,
        copies: 0,
        programs: 47_000_000,
    };
    assert_eq!(
        files_line(freed),
        "maintenance: 49.5 MB freed (caches 2.5 MB, add-on copies 0 B, old programs 47.0 MB)"
    );
}

#[test]
fn sizes_read_in_powers_of_1000() {
    assert_eq!(size_text(999), "999 B");
    assert_eq!(size_text(1_500), "1.5 KB");
    assert_eq!(size_text(26_000_000_000), "26.0 GB");
}

#[test]
fn the_database_is_compacted_once_a_week() {
    let dir = folder("db");
    let store = Store::open_in(&dir).unwrap();
    let first = 1_800_000_000;
    let day = 24 * 60 * 60;
    assert_eq!(
        maintain_database(&store, first).unwrap(),
        "maintenance: database: 0 programmes, 0 positions, 0 history entries removed; compacted"
    );
    assert_eq!(
        maintain_database(&store, first + 3 * day).unwrap(),
        "maintenance: database: 0 programmes, 0 positions, 0 history entries removed"
    );
    assert!(
        maintain_database(&store, first + 7 * day)
            .unwrap()
            .ends_with("; compacted")
    );
    drop(store);
    fs::remove_dir_all(&dir).unwrap();
}
