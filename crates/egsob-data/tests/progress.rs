// SPDX-License-Identifier: GPL-3.0-only
//! Where a movie or an episode was left, and the history (Chat Master D-335, D-336).

use egsob_data::{Database, Progress, ProgressEntry};

fn entry(media_id: &str, position_s: f64, updated_at: i64) -> ProgressEntry {
    ProgressEntry {
        media_id: media_id.to_owned(),
        position_s,
        duration_s: Some(600.0),
        updated_at,
        kind: "movie".to_owned(),
        title: "Big Buck Bunny".to_owned(),
        poster_url: Some("https://images.example/bbb.jpg".to_owned()),
        tmdb_id: 0,
    }
}

#[test]
fn a_saved_position_replaces_the_last_one() {
    let database = Database::open_in_memory().unwrap();
    let progress = Progress::new(&database);
    assert_eq!(progress.get("movie:tt1254207").unwrap(), None);
    progress.save(&entry("movie:tt1254207", 60.0, 100)).unwrap();
    progress.save(&entry("movie:tt1254207", 70.0, 110)).unwrap();
    assert_eq!(
        progress.get("movie:tt1254207").unwrap(),
        Some(entry("movie:tt1254207", 70.0, 110))
    );
    assert_eq!(progress.recent(20).unwrap().len(), 1);
}

#[test]
fn recent_entries_come_most_recent_first_up_to_the_limit() {
    let database = Database::open_in_memory().unwrap();
    let progress = Progress::new(&database);
    progress.save(&entry("movie:a", 60.0, 100)).unwrap();
    progress.save(&entry("movie:b", 60.0, 300)).unwrap();
    progress.save(&entry("movie:c", 60.0, 200)).unwrap();
    let ids = |limit| -> Vec<String> {
        (progress.recent(limit).unwrap().into_iter())
            .map(|entry| entry.media_id)
            .collect()
    };
    assert_eq!(ids(20), ["movie:b", "movie:c", "movie:a"]);
    assert_eq!(ids(2), ["movie:b", "movie:c"]);
}

#[test]
fn a_watched_title_leaves_the_progress_for_the_history() {
    let database = Database::open_in_memory().unwrap();
    let progress = Progress::new(&database);
    progress
        .save(&entry("movie:tt1254207", 590.0, 100))
        .unwrap();
    assert_eq!(progress.times_watched("movie:tt1254207").unwrap(), 0);
    progress
        .watched("movie:tt1254207", "Big Buck Bunny", 120)
        .unwrap();
    assert_eq!(progress.get("movie:tt1254207").unwrap(), None);
    assert_eq!(progress.times_watched("movie:tt1254207").unwrap(), 1);
}
