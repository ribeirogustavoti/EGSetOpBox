// SPDX-License-Identifier: GPL-3.0-only
//! A title's streams grouped by add-on in the add-ons' order, each with its add-on's lines
//! without emoji (Chat Master D-482, D-489), against a local server with two add-ons.

use std::fs;
use std::io::{self, BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::thread;
use std::time::{Duration, Instant};

use egsob_core::{Answer, CatalogQueries, MediaKind, Query, ScriptCatalogs, Store, StremioAdd};

const MANIFEST: &str =
    r#"{"id":"ID","name":"NAME","resources":["stream"],"types":["movie"],"idPrefixes":["tt"]}"#;

const ROUTES: &[(&str, &str)] = &[
    (
        "/b/stream/movie/tt1.json",
        r#"{"streams":[{"name":"Bee\n4k","title":"File.mkv\n👤 52 💾 14 GB","url":"https://v/b1.mp4"},
            {"description":"Second","url":"https://v/b2.mp4"}]}"#,
    ),
    (
        "/a/stream/movie/tt1.json",
        r#"{"streams":[{"name":"A","title":"One","url":"https://v/a1.mp4"}]}"#,
    ),
];

/// Answers each request with its route's body, or a manifest named after its folder.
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
            let folder = if line.contains("/b/") { "Bee" } else { "Ay" };
            let body = (ROUTES.iter())
                .find(|(path, _)| line.contains(path))
                .map_or_else(
                    || MANIFEST.replace("ID", folder).replace("NAME", folder),
                    |(_, body)| (*body).to_owned(),
                );
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            stream.write_all(response.as_bytes()).ok();
        }
    });
    Ok(format!("http://{address}"))
}

/// Adds the add-on at `url` to `store`, waiting at most 5 s.
fn add(store: &Store, url: &str) {
    let add = StremioAdd::start(url);
    let until = Instant::now() + Duration::from_secs(5);
    while add.poll(store).is_none() {
        assert!(Instant::now() < until, "{url} was not added");
        thread::sleep(Duration::from_millis(20));
    }
}

/// A new empty folder for this test.
fn temp_dir() -> io::Result<PathBuf> {
    let dir = std::env::temp_dir().join(format!("egsob-stream-lines-{}", std::process::id()));
    fs::remove_dir_all(&dir).ok();
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

#[test]
fn streams_come_by_add_on_in_its_order_with_its_lines() {
    let dir = temp_dir().unwrap();
    let store = Store::open_in(&dir).unwrap();
    let base = serve().unwrap();
    add(&store, &format!("{base}/b/manifest.json"));
    add(&store, &format!("{base}/a/manifest.json"));
    let queries = CatalogQueries::start_from(
        (&base, &base),
        &dir,
        Some(&store),
        ScriptCatalogs::default(),
    );
    queries.ask(Query::Streams {
        kind: MediaKind::Movie,
        id: "tt1".to_owned(),
    });
    let until = Instant::now() + Duration::from_secs(5);
    let streams = loop {
        if let Some(Answer::Streams { streams, .. }) = queries.take() {
            break streams;
        }
        assert!(Instant::now() < until, "no streams came");
        thread::sleep(Duration::from_millis(20));
    };
    let lines: Vec<(&str, &str, &str)> = (streams.iter())
        .map(|s| (s.addon.as_str(), s.name.as_str(), s.title.as_str()))
        .collect();
    assert_eq!(
        lines,
        [
            ("Bee", "Bee\n4k", "File.mkv\n52 14 GB"),
            ("Bee", "Bee", "Second"),
            ("Ay", "A", "One"),
        ]
    );
}
