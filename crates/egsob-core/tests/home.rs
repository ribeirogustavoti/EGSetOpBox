// SPDX-License-Identifier: GPL-3.0-only
//! Home's rows from a local TMDB, with their posters (Chat Master D-327, D-328, D-329).

use std::fs;
use std::io::{self, BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::thread;
use std::time::{Duration, Instant};

use egsob_core::{HomeFeed, HomeRows, MediaKind, Store, TMDB_KEY};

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

/// Answers each request with its body by path: the popular lists and one poster.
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
    );
    assert_eq!(feed.take(), Some(HomeRows::NoKey));
    let feed = HomeFeed::start_from(
        ("http://127.0.0.1:9", "http://127.0.0.1:9"),
        &dir.join("images"),
        None,
    );
    assert_eq!(feed.take(), Some(HomeRows::NoKey));
}

#[test]
fn the_popular_rows_come_with_their_posters() {
    let dir = temp_dir("rows").unwrap();
    let store = Store::open_in(&dir).unwrap();
    store.set_secret(TMDB_KEY, "key").unwrap();
    let base = serve().unwrap();
    let feed = HomeFeed::start_from((&base, &base), &dir.join("images"), Some(&store));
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
    );
    let until = Instant::now() + Duration::from_secs(5);
    let mut rows = None;
    while rows.is_none() && Instant::now() < until {
        rows = feed.take();
        thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(rows, Some(HomeRows::Rows(Vec::new())));
}
