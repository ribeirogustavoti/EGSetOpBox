// SPDX-License-Identifier: GPL-3.0-only
//! Home's banner.

use egsob_core::{CONTINUE_WATCHING, HomeRow, MediaKind, Poster, StremioTitle};

use super::Banner;

fn poster(kind: MediaKind, tmdb_id: u64, title: &str) -> Poster {
    Poster {
        kind,
        tmdb_id,
        stremio: (tmdb_id == 0).then(|| StremioTitle {
            addon: "https://addon.example/manifest.json".to_owned(),
            id: "tt0944947".to_owned(),
        }),
        title: title.to_owned(),
        poster_url: None,
        image: None,
    }
}

fn row(title: &str, posters: Vec<Poster>) -> HomeRow {
    HomeRow {
        title: title.to_owned(),
        posters,
    }
}

#[test]
fn the_latest_continue_watching_title_comes_first() {
    let rows = [
        row(
            CONTINUE_WATCHING,
            vec![poster(MediaKind::Series, 0, "Thrones")],
        ),
        row(
            "Popular movies",
            vec![poster(MediaKind::Movie, 27205, "Inception")],
        ),
    ];
    let banner = Banner::choose(&rows).unwrap();
    assert_eq!(banner.poster().title, "Thrones");
}

#[test]
fn without_continue_watching_the_first_popular_movie_is_shown() {
    let rows = [
        row(
            "Catalog · Add-on",
            vec![poster(MediaKind::Movie, 0, "Stremio")],
        ),
        row(
            "Popular series",
            vec![poster(MediaKind::Series, 1399, "Thrones")],
        ),
        row(
            "Popular movies",
            vec![poster(MediaKind::Movie, 27205, "Inception")],
        ),
    ];
    let banner = Banner::choose(&rows).unwrap();
    assert_eq!(banner.poster().title, "Inception");
    assert!(Banner::choose(&rows[..2]).is_none());
}
