// SPDX-License-Identifier: GPL-3.0-only
//! Catalog queries against a local TMDB, Stremio add-on and image server (Chat Master
//! D-327…D-334, D-342, D-345).

use std::fs;
use std::io::{self, BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use egsob_core::{
    Answer, CatalogQueries, MediaKind, Poster, Query, ScriptCatalogs, Store, StremioAdd,
    StremioTitle, TMDB_KEY, TestSource, TorrentSource,
};

const ROUTES: &[(&str, &str)] = &[
    (
        "/manifest.json",
        r#"{"id":"x","name":"Example","resources":["catalog","meta","stream"],"types":["movie","series"],
            "idPrefixes":["tt"],"catalogs":[{"type":"movie","id":"top","name":"Top"},
            {"type":"movie","id":"find","name":"Find","extra":[{"name":"search","isRequired":true}]}]}"#,
    ),
    (
        "/catalog/movie/find/search=ni.json",
        r#"{"metas":[{"id":"tt9","type":"movie","name":"Nine"}]}"#,
    ),
    (
        "/meta/series/tt9.json",
        r#"{"meta":{"id":"tt9","type":"series","name":"Nine","releaseInfo":"2020","description":"Story.",
            "videos":[{"id":"tt9:0:1","title":"Extra","season":0,"episode":1},
              {"id":"tt9:1:1","title":"Pilot","season":1,"episode":1}]}}"#,
    ),
    (
        "/stream/movie/tt9.json",
        r#"{"streams":[{"name":"Ex","title":"1080p","url":"https://v/9.mp4"},{"ytId":"abc"},
            {"infoHash":"0123"},{"externalUrl":"https://site"}]}"#,
    ),
    (
        "/movie/popular",
        r#"{"page":2,"total_pages":7,"results":[{"id":1,"title":"Movie","poster_path":"/m.jpg"}]}"#,
    ),
    (
        "/search/multi",
        r#"{"results":[{"id":2,"media_type":"tv","name":"Series"},{"id":3,"media_type":"person","name":"P"}]}"#,
    ),
    (
        "/tv/2/season/1",
        r#"{"episodes":[{"episode_number":1,"name":"Pilot","runtime":50}]}"#,
    ),
    (
        "/tv/2?",
        r#"{"id":2,"name":"Series","first_air_date":"2011-04-17","overview":"Story.","backdrop_path":"/b.jpg",
            "genres":[{"name":"Drama"}],"episode_run_time":[55],
            "seasons":[{"season_number":1,"name":"Season 1","episode_count":8}]}"#,
    ),
];

fn temp_dir(name: &str) -> io::Result<PathBuf> {
    let dir = std::env::temp_dir().join(format!("egsob-catalog-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// Answers each request with the body of the first route its line contains, an image
/// otherwise.
fn serve() -> io::Result<String> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let address = listener.local_addr()?;
    thread::spawn(move || {
        for connection in listener.incoming() {
            let Ok(mut stream) = connection else {
                return;
            };
            let mut line = String::new();
            if BufReader::new(&stream).read_line(&mut line).is_err() {
                return;
            }
            let body = (ROUTES.iter())
                .find(|(path, _)| line.contains(path))
                .map_or("jpeg", |(_, body)| body);
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            stream.write_all(response.as_bytes()).ok();
        }
    });
    Ok(format!("http://{address}"))
}

/// The queries of the TMDB API and image host in `tmdb` and of `store`, with no add-on
/// catalogs.
fn start(tmdb: (&str, &str), images: &Path, store: Option<&Store>) -> CatalogQueries {
    CatalogQueries::start_from(tmdb, images, store, ScriptCatalogs::default())
}

/// The queries of a store with a key, against the local server.
fn queries(name: &str) -> io::Result<(CatalogQueries, PathBuf)> {
    let dir = temp_dir(name)?;
    let store = Store::open_in(&dir).map_err(io::Error::other)?;
    store
        .set_secret(TMDB_KEY, "key")
        .map_err(io::Error::other)?;
    let base = serve()?;
    let images = dir.join("images");
    Ok((start((&base, &base), &images, Some(&store)), images))
}

/// The next `count` answers, waiting at most 5 s.
fn answers(queries: &CatalogQueries, count: usize) -> Vec<Answer> {
    let until = Instant::now() + Duration::from_secs(5);
    let mut got = Vec::new();
    while got.len() < count && Instant::now() < until {
        match queries.take() {
            Some(answer) => got.push(answer),
            None => thread::sleep(Duration::from_millis(20)),
        }
    }
    got
}

#[test]
fn a_page_comes_first_without_then_with_its_posters() {
    let (queries, images) = queries("page").unwrap();
    queries.ask(Query::Popular {
        kind: MediaKind::Movie,
        page: 2,
    });
    let got = answers(&queries, 2);
    let [
        Answer::Page {
            kind,
            page,
            total_pages,
            posters: first,
        },
        Answer::Page {
            posters: second, ..
        },
    ] = got.as_slice()
    else {
        panic!("{got:?}");
    };
    assert_eq!((*kind, *page, *total_pages), (MediaKind::Movie, 2, 7));
    assert_eq!(
        (first[0].title.as_str(), first[0].image.as_ref()),
        ("Movie", None)
    );
    let image = second[0].image.as_ref().unwrap();
    assert!(image.starts_with(&images));
    assert_eq!(fs::read_to_string(image).unwrap(), "jpeg");
}

#[test]
fn a_series_has_its_details_seasons_and_episodes() {
    let (queries, _images) = queries("details").unwrap();
    queries.ask(Query::Details {
        kind: MediaKind::Series,
        id: 2,
    });
    queries.ask(Query::Season { id: 2, number: 1 });
    let got = answers(&queries, 2);
    let [
        Answer::Details(details),
        Answer::Season {
            id,
            number,
            episodes,
        },
    ] = got.as_slice()
    else {
        panic!("{got:?}");
    };
    assert_eq!(details.poster.title, "Series");
    assert_eq!(
        (details.year, details.runtime_minutes),
        (Some(2011), Some(55))
    );
    assert_eq!(
        (details.genres.as_slice(), details.overview.as_str()),
        (&["Drama".to_owned()][..], "Story.")
    );
    assert!(details.backdrop.is_some());
    assert_eq!(
        (details.seasons[0].number, details.seasons[0].episodes),
        (1, 8)
    );
    assert_eq!((*id, *number), (2, 1));
    assert_eq!(
        (
            episodes[0].number,
            episodes[0].name.as_str(),
            episodes[0].runtime_minutes
        ),
        (1, "Pilot", Some(50))
    );
}

#[test]
fn a_search_finds_movies_and_series_only() {
    let (queries, _images) = queries("search").unwrap();
    queries.ask(Query::Search("ser".to_owned()));
    let got = answers(&queries, 1);
    let [Answer::Search { text, posters, .. }] = got.as_slice() else {
        panic!("{got:?}");
    };
    assert_eq!(text, "ser");
    let found: Vec<(MediaKind, &str)> =
        posters.iter().map(|p| (p.kind, p.title.as_str())).collect();
    assert_eq!(found, [(MediaKind::Series, "Series")]);
}

#[test]
fn without_a_key_or_a_server_each_query_says_so() {
    let dir = temp_dir("nokey").unwrap();
    let store = Store::open_in(&dir).unwrap();
    let none = start(
        ("http://127.0.0.1:9", "http://127.0.0.1:9"),
        &dir,
        Some(&store),
    );
    none.ask(Query::Search("x".to_owned()));
    assert_eq!(answers(&none, 1), [Answer::NoKey]);
    store.set_secret(TMDB_KEY, "secret-key").unwrap();
    let failing = start(
        ("http://127.0.0.1:9", "http://127.0.0.1:9"),
        &dir,
        Some(&store),
    );
    failing.ask(Query::Search("x".to_owned()));
    let got = answers(&failing, 1);
    let [Answer::Failed(message)] = got.as_slice() else {
        panic!("{got:?}");
    };
    assert!(message.starts_with("Search(\"x\"): "), "{message}");
    assert!(!message.contains("secret-key"), "{message}");
}

#[test]
fn without_a_key_a_stremio_title_has_its_details_and_streams() {
    let dir = temp_dir("stremio").unwrap();
    let store = Store::open_in(&dir).unwrap();
    let base = serve().unwrap();
    let add = StremioAdd::start(&format!("{base}/manifest.json"));
    let until = Instant::now() + Duration::from_secs(5);
    while add.poll(&store).is_none() {
        assert!(Instant::now() < until, "the add-on was not added");
        thread::sleep(Duration::from_millis(20));
    }
    let queries = start((&base, &base), &dir.join("images"), Some(&store));
    let poster = Poster {
        kind: MediaKind::Series,
        tmdb_id: 0,
        stremio: Some(StremioTitle {
            addon: format!("{base}/manifest.json"),
            id: "tt9".to_owned(),
        }),
        title: "Nine".to_owned(),
        poster_url: None,
        image: None,
    };
    queries.ask(Query::Meta(poster));
    queries.ask(Query::Streams {
        kind: MediaKind::Movie,
        id: "tt9".to_owned(),
    });
    let got = answers(&queries, 2);
    let [Answer::Details(details), Answer::Streams { id, streams }] = got.as_slice() else {
        panic!("{got:?}");
    };
    assert_eq!(
        (details.year, details.overview.as_str()),
        (Some(2020), "Story.")
    );
    assert_eq!(details.stream_id.as_deref(), Some("tt9"));
    let seasons: Vec<(u32, &str, u32)> = (details.seasons.iter())
        .map(|season| (season.number, season.name.as_str(), season.episodes))
        .collect();
    assert_eq!(seasons, [(1, "Season 1", 1), (0, "Specials", 1)]);
    assert_eq!(details.episodes[1].0, 1);
    assert_eq!(details.episodes[1].1.id.as_deref(), Some("tt9:1:1"));
    assert_eq!(id, "tt9");
    let sources: Vec<Option<&TestSource>> = streams.iter().map(|s| s.source.as_ref()).collect();
    assert_eq!(
        sources,
        [
            Some(&TestSource::Url("https://v/9.mp4".to_owned())),
            Some(&TestSource::Video("abc".to_owned())),
            Some(&TestSource::Torrent(TorrentSource {
                info_hash: "0123".to_owned(),
                file_index: None,
                trackers: Vec::new(),
            })),
        ]
    );
    assert_eq!(
        (streams[0].addon.as_str(), streams[0].title.as_str()),
        ("Example", "1080p")
    );
    queries.ask(Query::Search("ni".to_owned()));
    let got = answers(&queries, 2);
    let Some(Answer::Search {
        posters, catalogs, ..
    }) = got.last()
    else {
        panic!("{got:?}");
    };
    assert_eq!(posters.len(), 0, "no TMDB without a key");
    let rows: Vec<(&str, usize)> = (catalogs.iter())
        .map(|row| (row.title.as_str(), row.posters.len()))
        .collect();
    assert_eq!(rows, [("Find · Example", 1)]);
}
