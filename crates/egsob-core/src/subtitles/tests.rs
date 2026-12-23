// SPDX-License-Identifier: GPL-3.0-only
//! `OpenSubtitles`' query of a media id.

use egsob_subtitles::Query;

use super::{USER_AGENT, query, stremio_id};

#[test]
fn a_movie_and_an_episode_give_their_imdb_query() {
    assert_eq!(
        query("movie:tt1254207"),
        Some(Query {
            imdb: 1_254_207,
            episode: None
        })
    );
    assert_eq!(
        query("series:tt0944947:1:2"),
        Some(Query {
            imdb: 944_947,
            episode: Some((1, 2))
        })
    );
}

#[test]
fn ids_that_are_not_imdbs_give_none() {
    assert_eq!(query("movie:kitsu:1"), None);
    assert_eq!(query("series:tt1:x:2"), None);
    assert_eq!(query("series:tt1"), None);
    assert_eq!(query("tt1"), None);
}

#[test]
fn the_stremio_id_follows_the_kind() {
    assert_eq!(stremio_id("series:tt0944947:1:2"), "tt0944947:1:2");
    assert_eq!(stremio_id("movie:tt1"), "tt1");
}

#[test]
fn the_box_names_itself_with_its_version() {
    assert!(USER_AGENT.starts_with("EGSetOpBox v0."));
}
