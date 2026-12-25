// SPDX-License-Identifier: GPL-3.0-only
//! Home's rows from a local TMDB, with their posters (Chat Master D-327, D-328, D-329).

use std::fs;
use std::io::{self, BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::thread;
use std::time::{Duration, Instant};

use egsob_core::{
    CONTINUE_WATCHING, CoreError, HomeFeed, HomeRows, LoadedAddons, MediaKind, Saved,
    ScriptCatalogs, Store, StremioAdd, StremioTitle, TMDB_KEY, Watch, episode_id, movie_id,
};

const MOVIES: &str =
    r#"{"page":1,"total_pages":1,"results":[{"id":1,"title":"Movie","poster_path":"/m.jpg"}]}"#;
const SERIES: &str =
    r#"{"page":1,"total_pages":1,"results":[{"id":2,"name":"Series","poster_path":null}]}"#;

fn temp_dir(name: &str) -> io::Result<PathBuf> {
    let dir = std::env::temp_dir().join(format!("egsob-home-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// A Stremio add-on with a catalog of movies, one of channels and one that needs a search.
const MANIFEST: &str = r#"{"id":"x","name":"Example","resources":["catalog","meta"],"types":["movie"],
 "catalogs":[{"type":"movie","id":"top","name":"Top"},{"type":"tv","id":"tv"},
  {"type":"movie","id":"find","extra":[{"name":"search","isRequired":true}]}]}"#;

const CATALOG: &str = r#"{"metas":[{"id":"tt1","type":"movie","name":"One","poster":"/one.jpg"},
 {"id":"c1","type":"channel","name":"Channel"}]}"#;

/// Answers each request with its body by path: the popular lists, a Stremio add-on and one
/// poster.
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
            let body = if line.contains("/movie/popular") {
                MOVIES
            } else if line.contains("/tv/popular") {
                SERIES
            } else if line.contains("/manifest.json") {
                MANIFEST
            } else if line.contains("/catalog/movie/top.json") {
                CATALOG
            } else {
                "jpeg"
            };
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            stream.write_all(response.as_bytes()).ok();
        }
    });
    Ok(format!("http://{address}"))
}

/// The feed's rows once their posters are there, or the last rows after 5 s.
fn last_rows(feed: &HomeFeed) -> Option<HomeRows> {
    let until = Instant::now() + Duration::from_secs(5);
    let mut seen = Vec::new();
    while Instant::now() < until && seen.len() < 2 {
        if let Some(rows) = feed.take() {
            seen.push(rows);
        }
        thread::sleep(Duration::from_millis(20));
    }
    seen.pop()
}

#[test]
fn without_a_key_home_says_so() {
    let dir = temp_dir("nokey").unwrap();
    let store = Store::open_in(&dir).unwrap();
    let feed = HomeFeed::start_from(
        ("http://127.0.0.1:9", "http://127.0.0.1:9"),
        &dir.join("images"),
        Some(&store),
        ScriptCatalogs::default(),
    );
    assert_eq!(feed.take(), Some(HomeRows::NoKey(Vec::new())));
    let feed = HomeFeed::start_from(
        ("http://127.0.0.1:9", "http://127.0.0.1:9"),
        &dir.join("images"),
        None,
        ScriptCatalogs::default(),
    );
    assert_eq!(feed.take(), Some(HomeRows::NoKey(Vec::new())));
}

/// Adds the add-on at `url` to `store`.
fn add_addon(store: &Store, url: &str) {
    let add = StremioAdd::start(url);
    let until = Instant::now() + Duration::from_secs(5);
    while add.poll(store).is_none() {
        assert!(Instant::now() < until, "the add-on was not added");
        thread::sleep(Duration::from_millis(20));
    }
}

/// Saves `media_id` of `kind` (TMDB id `tmdb_id`) half watched at `at`.
fn half_watched(
    store: &Store,
    media_id: String,
    kind: MediaKind,
    tmdb_id: u64,
    at: i64,
) -> Result<Saved, CoreError> {
    let title = format!("{media_id} title");
    let watch = Watch {
        media_id,
        kind,
        title,
        poster_url: None,
        tmdb_id,
    };
    store.save_progress(&watch, 300.0, Some(600.0), at)
}

#[test]
fn continue_watching_comes_first_one_tile_per_title() {
    let dir = temp_dir("continue").unwrap();
    let store = Store::open_in(&dir).unwrap();
    store.set_secret(TMDB_KEY, "key").unwrap();
    let base = serve().unwrap();
    let url = format!("{base}/manifest.json");
    add_addon(&store, &url);
    half_watched(&store, movie_id("tt1"), MediaKind::Movie, 0, 100).unwrap();
    half_watched(&store, movie_id("tt7"), MediaKind::Movie, 7, 200).unwrap();
    half_watched(&store, episode_id("tt9", 1, 1), MediaKind::Series, 9, 300).unwrap();
    half_watched(&store, episode_id("tt9", 1, 2), MediaKind::Series, 9, 400).unwrap();
    half_watched(&store, episode_id("tt5", 1, 1), MediaKind::Series, 0, 500).unwrap();
    let feed = HomeFeed::start_from(
        (&base, &base),
        &dir.join("images"),
        Some(&store),
        ScriptCatalogs::default(),
    );
    let Some(HomeRows::Rows(rows)) = last_rows(&feed) else {
        panic!("no rows");
    };
    let titles: Vec<&str> = rows.iter().map(|row| row.title.as_str()).collect();
    let catalog = "Top · Example";
    let expected = [
        CONTINUE_WATCHING,
        "Popular movies",
        "Popular series",
        catalog,
    ];
    assert_eq!(titles, expected);
    let shown: Vec<(u64, &str)> = (rows[0].posters.iter())
        .map(|poster| (poster.tmdb_id, poster.title.as_str()))
        .collect();
    let series = "series:tt9:1:2 title";
    let movies = ["movie:tt7 title", "movie:tt1 title"];
    assert_eq!(shown, [(9, series), (7, movies[0]), (0, movies[1])]);
    let stremio = StremioTitle {
        addon: url,
        id: "tt1".to_owned(),
    };
    assert_eq!(rows[0].posters[2].stremio, Some(stremio));
    assert_eq!(rows[0].posters[0].kind, MediaKind::Series);
}

#[test]
fn without_a_key_the_stremio_catalogs_still_show() {
    let dir = temp_dir("stremio").unwrap();
    let store = Store::open_in(&dir).unwrap();
    let base = serve().unwrap();
    let url = format!("{base}/manifest.json");
    add_addon(&store, &url);
    let feed = HomeFeed::start_from(
        (&base, &base),
        &dir.join("images"),
        Some(&store),
        ScriptCatalogs::default(),
    );
    let Some(HomeRows::NoKey(rows)) = last_rows(&feed) else {
        panic!("no rows");
    };
    let titles: Vec<&str> = rows.iter().map(|row| row.title.as_str()).collect();
    assert_eq!(titles, ["Top · Example"]);
    let one = &rows[0].posters;
    assert_eq!(one.len(), 1, "only movies and series");
    let stremio = StremioTitle {
        addon: url,
        id: "tt1".to_owned(),
    };
    assert_eq!(
        (one[0].stremio.as_ref(), one[0].title.as_str()),
        (Some(&stremio), "One")
    );
}

#[test]
fn the_popular_rows_come_with_their_posters() {
    let dir = temp_dir("rows").unwrap();
    let store = Store::open_in(&dir).unwrap();
    store.set_secret(TMDB_KEY, "key").unwrap();
    let base = serve().unwrap();
    let feed = HomeFeed::start_from(
        (&base, &base),
        &dir.join("images"),
        Some(&store),
        ScriptCatalogs::default(),
    );
    let Some(HomeRows::Rows(rows)) = last_rows(&feed) else {
        panic!("no rows");
    };
    let titles: Vec<&str> = rows.iter().map(|row| row.title.as_str()).collect();
    assert_eq!(titles, ["Popular movies", "Popular series"]);
    let movie = &rows[0].posters[0];
    assert_eq!(
        (movie.kind, movie.tmdb_id, movie.title.as_str()),
        (MediaKind::Movie, 1, "Movie")
    );
    let image = movie.image.as_ref().unwrap();
    assert_eq!(fs::read_to_string(image).unwrap(), "jpeg");
    let series = &rows[1].posters[0];
    assert_eq!(
        (series.kind, series.image.as_ref()),
        (MediaKind::Series, None)
    );
}

#[test]
fn a_row_that_fails_is_left_out() {
    let dir = temp_dir("failed").unwrap();
    let store = Store::open_in(&dir).unwrap();
    store.set_secret(TMDB_KEY, "key").unwrap();
    let feed = HomeFeed::start_from(
        ("http://127.0.0.1:9", "http://127.0.0.1:9"),
        &dir.join("images"),
        Some(&store),
        ScriptCatalogs::default(),
    );
    let until = Instant::now() + Duration::from_secs(5);
    let mut rows = None;
    while rows.is_none() && Instant::now() < until {
        rows = feed.take();
        thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(rows, Some(HomeRows::Rows(Vec::new())));
}

/// An API 3 add-on with two catalogs, the second one throwing.
const DOCS_MANIFEST: &str = r#"
[addon]
id = "test.docs"
name = "Docs"
version = "1.0.0"
api = 3

[[catalog]]
id = "new"
name = "New"

[[catalog]]
id = "broken"
name = "Broken"

[script]
entry = "main.rhai"
"#;

const DOCS_SCRIPT: &str = r#"
    fn catalog(id) {
        if id == "broken" { throw #{ reason: "No titles today" } }
        [
            #{ id: "p1", name: "Film", poster: "https://img.example/1.jpg" },
            #{ id: "s1", name: "Series", kind: "series" },
        ]
    }
"#;

#[test]
fn an_add_on_s_catalogs_are_rows_after_the_others() {
    let dir = temp_dir("script").unwrap();
    let folder = dir.join("addons/test.docs");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("manifest.toml"), DOCS_MANIFEST).unwrap();
    fs::write(folder.join("main.rhai"), DOCS_SCRIPT).unwrap();
    let store = Store::open_in(&dir).unwrap();
    let addons = LoadedAddons::load(&dir.join("addons"), Some(&store));
    let scripts = addons.script_catalogs(Some(&store));
    assert_eq!(scripts.len(), 1);
    let none = "http://127.0.0.1:9";
    let feed = HomeFeed::start_from((none, none), &dir.join("images"), Some(&store), scripts);
    let Some(HomeRows::NoKey(rows)) = last_rows(&feed) else {
        panic!("no rows");
    };
    let titles: Vec<&str> = rows.iter().map(|row| row.title.as_str()).collect();
    assert_eq!(titles, ["New · Docs"]);
    let shown: Vec<(MediaKind, &str, Option<&StremioTitle>)> = (rows[0].posters.iter())
        .map(|poster| (poster.kind, poster.title.as_str(), poster.stremio.as_ref()))
        .collect();
    let title = |id: &str| StremioTitle {
        addon: "test.docs".to_owned(),
        id: format!("test.docs:{id}"),
    };
    let (film, series) = (title("p1"), title("s1"));
    let expected = [
        (MediaKind::Movie, "Film", Some(&film)),
        (MediaKind::Series, "Series", Some(&series)),
    ];
    assert_eq!(shown, expected);
    assert_eq!(rows[0].posters[1].poster_url, None);
    store.set_addon_enabled("test.docs", false).unwrap();
    assert!(addons.script_catalogs(Some(&store)).is_empty());
}
