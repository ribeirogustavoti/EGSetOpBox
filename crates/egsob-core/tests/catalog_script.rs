// SPDX-License-Identifier: GPL-3.0-only
//! An API 3 add-on's title: its details, episodes and streams (Chat Master D-470).

use std::fs;
use std::io;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use egsob_core::{
    Answer, CatalogQueries, EpisodeInfo, LoadedAddons, MediaKind, Poster, Query, SeasonInfo, Store,
    StremioTitle, TestSource, WidevineStream,
};

const MANIFEST: &str = r#"
[addon]
id = "docs.test"
name = "Docs"
version = "1.0.0"
api = 3

[[catalog]]
id = "new"
name = "New"

[script]
entry = "main.rhai"
"#;

const SCRIPT: &str = r#"
    fn catalog(id) {
        [#{ id: "c1", name: "Series", kind: "series" }]
    }
    fn meta(id) {
        #{
            id: id, name: "The Series", kind: "series", overview: "About it", year: 2024,
            genres: ["Documentary"],
            videos: [
                #{ id: id + "-1", name: "First", episode: 1 },
                #{ id: id + "-2", name: "Second", episode: 2 },
            ],
        }
    }
    fn streams(id) {
        [#{ url: "https://cdn.example/" + id + ".m3u8", name: "Docs", title: "720p" }]
    }
"#;

fn temp_dir(name: &str) -> io::Result<PathBuf> {
    let dir = std::env::temp_dir().join(format!("egsob-script-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("addons/docs.test"))?;
    Ok(dir)
}

/// The next answer, waiting at most 5 s.
fn answer(queries: &CatalogQueries) -> Answer {
    let until = Instant::now() + Duration::from_secs(5);
    loop {
        if let Some(answer) = queries.take() {
            return answer;
        }
        assert!(Instant::now() < until, "no answer");
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn an_add_on_s_series_has_its_details_episodes_and_streams() {
    let dir = temp_dir("details").unwrap();
    let folder = dir.join("addons/docs.test");
    fs::write(folder.join("manifest.toml"), MANIFEST).unwrap();
    fs::write(folder.join("main.rhai"), SCRIPT).unwrap();
    let store = Store::open_in(&dir).unwrap();
    let addons = LoadedAddons::load(&dir.join("addons"), Some(&store));
    let scripts = addons.script_catalogs(Some(&store));
    let none = "http://127.0.0.1:9";
    let queries = CatalogQueries::start_from((none, none), &dir.join("images"), None, scripts);
    queries.ask(Query::Meta(Poster {
        kind: MediaKind::Series,
        tmdb_id: 0,
        stremio: Some(StremioTitle {
            addon: "docs.test".to_owned(),
            id: "docs.test:c1".to_owned(),
        }),
        title: "Series".to_owned(),
        poster_url: None,
        image: None,
    }));
    let Answer::Details(details) = answer(&queries) else {
        panic!("no details");
    };
    assert_eq!(details.poster.title, "The Series");
    assert_eq!(details.year, Some(2024));
    assert_eq!(details.overview, "About it");
    assert_eq!(details.genres, ["Documentary"]);
    assert_eq!(details.stream_id.as_deref(), Some("docs.test:c1"));
    let season = SeasonInfo {
        number: 1,
        name: "Season 1".to_owned(),
        episodes: 2,
    };
    assert_eq!(details.seasons, [season]);
    let ids: Vec<(u32, Option<&str>)> = (details.episodes.iter())
        .map(|(season, EpisodeInfo { id, .. })| (*season, id.as_deref()))
        .collect();
    assert_eq!(
        ids,
        [(1, Some("docs.test:c1-1")), (1, Some("docs.test:c1-2"))]
    );
    let id = "docs.test:c1-2".to_owned();
    queries.ask(Query::Streams {
        kind: MediaKind::Series,
        id: id.clone(),
    });
    let Answer::Streams { id: asked, streams } = answer(&queries) else {
        panic!("no streams");
    };
    assert_eq!(asked, id);
    assert_eq!(streams.len(), 1);
    assert_eq!(streams[0].addon, "Docs");
    let url = "https://cdn.example/c1-2.m3u8".to_owned();
    assert_eq!(streams[0].source, Some(TestSource::Url(url)));
}

/// One stream protected by Widevine, one clear.
const PROTECTED: &str = r#"
    fn streams(id) {
        [
            #{ url: "https://cdn.example/" + id + ".mpd", name: "Docs", title: "DRM",
               licence: "https://licence.example/widevine" },
            #{ url: "https://cdn.example/" + id + ".m3u8", name: "Docs", title: "Clear" },
        ]
    }
"#;

#[test]
fn a_stream_with_a_licence_plays_through_widevine_and_one_without_is_a_url() {
    let dir = temp_dir("widevine").unwrap();
    let folder = dir.join("addons/docs.test");
    fs::write(folder.join("manifest.toml"), MANIFEST).unwrap();
    fs::write(folder.join("main.rhai"), PROTECTED).unwrap();
    let store = Store::open_in(&dir).unwrap();
    let addons = LoadedAddons::load(&dir.join("addons"), Some(&store));
    let scripts = addons.script_catalogs(Some(&store));
    let none = "http://127.0.0.1:9";
    let queries = CatalogQueries::start_from((none, none), &dir.join("images"), None, scripts);
    let id = "docs.test:f1".to_owned();
    queries.ask(Query::Streams {
        kind: MediaKind::Movie,
        id: id.clone(),
    });
    let Answer::Streams { id: asked, streams } = answer(&queries) else {
        panic!("no streams");
    };
    assert_eq!(asked, id);
    let sources: Vec<_> = streams.into_iter().map(|stream| stream.source).collect();
    let widevine = WidevineStream {
        manifest: "https://cdn.example/f1.mpd".to_owned(),
        licence: "https://licence.example/widevine".to_owned(),
    };
    let url = "https://cdn.example/f1.m3u8".to_owned();
    assert_eq!(
        sources,
        [
            Some(TestSource::Widevine(widevine)),
            Some(TestSource::Url(url))
        ]
    );
    fs::remove_dir_all(dir).unwrap();
}
