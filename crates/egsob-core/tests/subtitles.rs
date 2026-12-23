// SPDX-License-Identifier: GPL-3.0-only
//! Fetching a subtitle found online: from the files kept, or refused without a key.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use egsob_core::{Fetched, OnlineSubtitle, SubtitleFetch, SubtitleSource};

/// A new empty folder for `test` in the system's temporary folder.
fn folder(test: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("egsob-fetch-{}-{test}", std::process::id()));
    std::fs::remove_dir_all(&dir).ok();
    dir
}

/// `OpenSubtitles`' file `file_id` in Portuguese of Brazil.
fn subtitle(file_id: u64) -> OnlineSubtitle {
    OnlineSubtitle {
        language: "pt-BR".to_owned(),
        label: "Film.2010".to_owned(),
        source: SubtitleSource::OpenSubtitles(file_id),
    }
}

/// What `fetch` gave, waiting at most 10 s.
fn wait(fetch: &SubtitleFetch) -> Fetched {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        if let Some(fetched) = fetch.poll() {
            return fetched;
        }
        assert!(Instant::now() < deadline, "timed out");
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn a_kept_file_is_used_without_a_download() {
    let dir = folder("kept");
    std::fs::create_dir_all(&dir).unwrap();
    let kept = dir.join("opensubtitles-42.srt");
    std::fs::write(&kept, "1\nOlá\n").unwrap();
    let fetched = wait(&SubtitleFetch::start_in(&dir, None, &subtitle(42)));
    assert_eq!(fetched, Fetched::File(kept));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn without_a_key_nothing_is_downloaded() {
    let dir = folder("nokey");
    let fetched = wait(&SubtitleFetch::start_in(&dir, None, &subtitle(7)));
    assert_eq!(
        fetched,
        Fetched::Failed("no OpenSubtitles API key".to_owned())
    );
    assert!(!dir.exists());
}
