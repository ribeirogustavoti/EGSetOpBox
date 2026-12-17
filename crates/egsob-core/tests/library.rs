// SPDX-License-Identifier: GPL-3.0-only
//! Where a movie or an episode was left, and whether to offer to resume it (Chat Master
//! D-335).

use std::fs;
use std::io;
use std::path::PathBuf;

use egsob_core::{
    Left, MediaKind, Poster, Saved, Store, StremioTitle, Watch, episode_id, movie_id,
};

fn temp_dir(name: &str) -> io::Result<PathBuf> {
    let dir = std::env::temp_dir().join(format!("egsob-library-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

fn watch(media_id: String) -> Watch {
    Watch {
        media_id,
        kind: MediaKind::Movie,
        title: "Big Buck Bunny".to_owned(),
        poster_url: None,
        tmdb_id: 0,
    }
}

#[test]
fn media_ids_name_the_movie_or_the_episode() {
    assert_eq!(movie_id("tt1254207"), "movie:tt1254207");
    assert_eq!(episode_id("tt0944947", 1, 2), "series:tt0944947:1:2");
}

#[test]
fn a_position_between_2_and_90_percent_is_offered_to_resume() {
    let dir = temp_dir("resume").unwrap();
    let store = Store::open_in(&dir).unwrap();
    let bunny = watch(movie_id("tt1254207"));
    assert_eq!(store.resume_at(&bunny.media_id), None);
    let saved = store.save_progress(&bunny, 300.0, Some(600.0), 100);
    assert_eq!(saved.unwrap(), Saved::Progress);
    assert_eq!(store.resume_at(&bunny.media_id), Some(300.0));
    let saved = store.save_progress(&bunny, 6.0, Some(600.0), 110);
    assert_eq!(saved.unwrap(), Saved::Nothing);
    assert_eq!(store.resume_at(&bunny.media_id), Some(300.0));
    let saved = store.save_progress(&bunny, 300.0, None, 120);
    assert_eq!(saved.unwrap(), Saved::Nothing);
    drop(store);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn past_90_percent_the_title_is_watched_and_not_offered_again() {
    let dir = temp_dir("watched").unwrap();
    let store = Store::open_in(&dir).unwrap();
    let episode = watch(episode_id("tt0944947", 1, 1));
    store
        .save_progress(&episode, 300.0, Some(600.0), 100)
        .unwrap();
    let saved = store.save_progress(&episode, 550.0, Some(600.0), 110);
    assert_eq!(saved.unwrap(), Saved::Watched);
    assert_eq!(store.resume_at(&episode.media_id), None);
    drop(store);
    fs::remove_dir_all(dir).unwrap();
}

fn poster(kind: MediaKind, tmdb_id: u64, stremio: Option<&str>) -> Poster {
    Poster {
        kind,
        tmdb_id,
        stremio: stremio.map(|id| StremioTitle {
            addon: "https://addon.example/manifest.json".to_owned(),
            id: id.to_owned(),
        }),
        title: "A title".to_owned(),
        poster_url: None,
        image: None,
    }
}

#[test]
fn continue_watching_titles_tell_where_they_were_left() {
    let dir = temp_dir("left").unwrap();
    let store = Store::open_in(&dir).unwrap();
    let mut movie = watch(movie_id("tt1254207"));
    movie.tmdb_id = 10378;
    store
        .save_progress(&movie, 150.0, Some(600.0), 100)
        .unwrap();
    let mut episode = watch(episode_id("tt0944947", 2, 3));
    episode.kind = MediaKind::Series;
    store
        .save_progress(&episode, 300.0, Some(1000.0), 200)
        .unwrap();
    let posters = [
        poster(MediaKind::Movie, 10378, None),
        poster(MediaKind::Series, 0, Some("tt0944947")),
        poster(MediaKind::Movie, 42, None),
    ];
    let left = store.left_at(&posters);
    assert_eq!(
        left,
        vec![
            Some(Left {
                share: 0.25,
                episode: None
            }),
            Some(Left {
                share: 0.3,
                episode: Some((2, 3))
            }),
            None,
        ]
    );
}
