// SPDX-License-Identifier: GPL-3.0-only
//! Pruning and compacting the database (Chat Master D-510).

use std::fs;
use std::io;
use std::path::PathBuf;

use egsob_data::{
    AddonEntry, Addons, ChannelEntry, ChannelGuide, Channels, DataError, Database, Guide,
    GuideProgramme, Progress, ProgressEntry, Pruned,
};

/// A fresh directory for one test, removed when dropped.
struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> io::Result<Self> {
        let path = std::env::temp_dir().join(format!("egsob-prune-{name}-{}", std::process::id()));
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

fn programme(start: i64, stop: i64, title: &str) -> GuideProgramme {
    GuideProgramme {
        start,
        stop,
        title: title.to_owned(),
        description: None,
    }
}

fn entry(media_id: &str, updated_at: i64) -> ProgressEntry {
    ProgressEntry {
        media_id: media_id.to_owned(),
        position_s: 60.0,
        duration_s: Some(600.0),
        updated_at,
        kind: "movie".to_owned(),
        title: "Big Buck Bunny".to_owned(),
        poster_url: None,
        tmdb_id: 0,
    }
}

/// Fills `database` with programmes ending at 100, 200 and 300 on channel `One`, positions
/// saved at 1 000 and 2 000, and history entries watched at 1 000 and 2 000.
fn fill(database: &Database) -> Result<(), DataError> {
    let addon = AddonEntry {
        id: "a.news",
        name: "News",
        version: "1.0.0",
    };
    Addons::new(database).sync(&[addon])?;
    let channel = ChannelEntry {
        addon: "a.news",
        name: "One",
        number: Some(1),
        group: "News",
        source: "youtube:@example",
    };
    Channels::new(database).sync(&[channel])?;
    let day = [
        programme(0, 100, "Early"),
        programme(100, 200, "Now"),
        programme(200, 300, "Later"),
    ];
    Guide::new(database).replace(&[ChannelGuide {
        addon: "a.news",
        name: "One",
        programmes: &day,
    }])?;
    let progress = Progress::new(database);
    progress.save(&entry("movie:old", 1_000))?;
    progress.save(&entry("movie:new", 2_000))?;
    progress.watched("movie:seen", "Seen", 1_000)?;
    progress.watched("movie:seen", "Seen", 2_000)?;
    Ok(())
}

fn titles(database: &Database) -> Result<Vec<String>, DataError> {
    let programmes = Guide::new(database).between("a.news", "One", 0, 1_000)?;
    Ok(programmes
        .into_iter()
        .map(|programme| programme.title)
        .collect())
}

#[test]
fn prune_removes_what_is_older_than_each_limit() {
    let database = Database::open_in_memory().unwrap();
    fill(&database).unwrap();
    let pruned = database.prune(200, 1_500).unwrap();
    let expected = Pruned {
        programmes: 1,
        positions: 1,
        history: 1,
    };
    assert_eq!(pruned, expected);
    assert_eq!(titles(&database).unwrap(), ["Now", "Later"]);
    let progress = Progress::new(&database);
    assert_eq!(progress.get("movie:old").unwrap(), None);
    assert_eq!(
        progress.get("movie:new").unwrap(),
        Some(entry("movie:new", 2_000))
    );
    assert_eq!(progress.times_watched("movie:seen").unwrap(), 1);
}

#[test]
fn prune_with_nothing_old_removes_nothing() {
    let database = Database::open_in_memory().unwrap();
    fill(&database).unwrap();
    assert_eq!(database.prune(0, 0).unwrap(), Pruned::default());
    assert_eq!(titles(&database).unwrap(), ["Early", "Now", "Later"]);
    let progress = Progress::new(&database);
    assert_eq!(progress.recent(20).unwrap().len(), 2);
    assert_eq!(progress.times_watched("movie:seen").unwrap(), 2);
}

#[test]
fn compact_keeps_the_rows() {
    let dir = TempDir::new("compact").unwrap();
    let path = dir.0.join("egsob.db");
    let database = Database::open(&path).unwrap();
    fill(&database).unwrap();
    database.compact().unwrap();
    assert_eq!(titles(&database).unwrap(), ["Early", "Now", "Later"]);
    let progress = Progress::new(&database);
    assert_eq!(progress.recent(20).unwrap().len(), 2);
    assert_eq!(progress.times_watched("movie:seen").unwrap(), 2);
}
