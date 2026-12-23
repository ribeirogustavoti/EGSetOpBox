// SPDX-License-Identifier: GPL-3.0-only
//! The subtitle files kept on disk.

use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use egsob_subtitles::{MAX_SUBTITLES, SubtitleCache};

/// A new empty folder for `test` in the system's temporary folder.
fn folder(test: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("egsob-subs-{}-{test}", std::process::id()));
    std::fs::remove_dir_all(&dir).ok();
    dir
}

/// Sets the time `path` was last used to `seconds` ago.
fn age(path: &PathBuf, seconds: u64) {
    let file = std::fs::File::options().append(true).open(path);
    let file = file.unwrap_or_else(|e| panic!("{e}"));
    let when = SystemTime::now() - Duration::from_secs(seconds);
    file.set_modified(when).unwrap_or_else(|e| panic!("{e}"));
}

#[test]
fn a_kept_file_is_found_again_with_its_text() {
    let dir = folder("found");
    let cache = SubtitleCache::new(&dir, 3);
    assert_eq!(cache.get("opensubtitles-1"), None);
    let path = cache.put("opensubtitles-1", "1\nOlá\n").unwrap();
    assert_eq!(cache.get("opensubtitles-1"), Some(path.clone()));
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "1\nOlá\n");
    assert_eq!(path.file_name().unwrap(), "opensubtitles-1.srt");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn odd_characters_stay_inside_the_folder() {
    let dir = folder("odd");
    let cache = SubtitleCache::new(&dir, 3);
    let path = cache.put("../stremio/tt1:2 en", "x").unwrap();
    assert_eq!(path.parent(), Some(dir.as_path()));
    assert_eq!(path.file_name().unwrap(), ".._stremio_tt1_2_en.srt");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn the_least_recently_used_go_past_the_limit() {
    let dir = folder("limit");
    let cache = SubtitleCache::new(&dir, 2);
    let a = cache.put("a", "a").unwrap();
    let b = cache.put("b", "b").unwrap();
    age(&a, 30);
    age(&b, 20);
    assert!(cache.get("a").is_some());
    cache.put("c", "c").unwrap();
    assert!(cache.get("a").is_some());
    assert_eq!(cache.get("b"), None);
    assert!(cache.get("c").is_some());
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn the_51st_file_removes_the_least_used_one() {
    let dir = folder("max");
    let cache = SubtitleCache::new(&dir, MAX_SUBTITLES);
    for n in 0..MAX_SUBTITLES {
        let path = cache.put(&format!("opensubtitles-{n}"), "x").unwrap();
        age(&path, 1000 - n as u64);
    }
    cache.put("opensubtitles-new", "x").unwrap();
    assert_eq!(cache.get("opensubtitles-0"), None);
    assert!(cache.get("opensubtitles-1").is_some());
    assert!(cache.get("opensubtitles-new").is_some());
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), MAX_SUBTITLES);
    std::fs::remove_dir_all(&dir).ok();
}
