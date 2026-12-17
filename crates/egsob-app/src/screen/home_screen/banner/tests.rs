// SPDX-License-Identifier: GPL-3.0-only
//! Home's banner.

use egsob_core::{
    CONTINUE_WATCHING, HomeRow, Left, MediaKind, Poster, Query, StremioTitle, TitleDetails,
};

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
fn the_latest_continue_watching_title_comes_first_with_its_episode() {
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
    let left = [Some(Left {
        share: 0.5,
        episode: Some((2, 3)),
    })];
    let (banner, query) = Banner::choose(&rows, &left).unwrap();
    assert_eq!(banner.poster().title, "Thrones");
    assert_eq!(banner.episode(), Some((2, 3)));
    assert!(matches!(query, Query::Meta(_)));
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
    let (banner, query) = Banner::choose(&rows, &[]).unwrap();
    assert_eq!(banner.poster().title, "Inception");
    assert_eq!(banner.episode(), None);
    assert_eq!(
        query,
        Query::Details {
            kind: MediaKind::Movie,
            id: 27205
        }
    );
    assert!(Banner::choose(&rows[..2], &[]).is_none());
}

#[test]
fn the_banner_takes_only_its_own_titles_details() {
    let rows = [row(
        "Popular movies",
        vec![poster(MediaKind::Movie, 27205, "Inception")],
    )];
    let (mut banner, _) = Banner::choose(&rows, &[]).unwrap();
    let (same, _) = Banner::choose(&rows, &[]).unwrap();
    assert!(banner.shows(&same));
    let details = |id| TitleDetails {
        poster: poster(MediaKind::Movie, id, "Inception"),
        year: Some(2010),
        runtime_minutes: Some(148),
        genres: Vec::new(),
        overview: "A thief".to_owned(),
        backdrop: None,
        stream_id: None,
        episodes: Vec::new(),
        seasons: Vec::new(),
    };
    banner.take_details(&details(1));
    assert_eq!(banner.info(), None);
    banner.take_details(&details(27205));
    assert_eq!(
        banner.info().map(|info| info.overview.as_str()),
        Some("A thief")
    );
}
