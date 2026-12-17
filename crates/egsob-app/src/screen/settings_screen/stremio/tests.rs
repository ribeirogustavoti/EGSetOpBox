// SPDX-License-Identifier: GPL-3.0-only
//! The Stremio add-on rows of Settings.

use std::fs;
use std::io::{self, Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::thread;
use std::time::{Duration, Instant};

use egsob_core::Store;

use super::{StremioOk, StremioRows};

const MANIFEST: &str = r#"{"id":"x","name":"Example","resources":["stream"],"types":["movie"]}"#;

fn temp_dir(name: &str) -> io::Result<PathBuf> {
    let dir = std::env::temp_dir().join(format!("egsob-app-stremio-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// Serves the manifest once on a local port; its URL.
fn serve_manifest() -> io::Result<String> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let url = format!("http://{}/manifest.json", listener.local_addr()?);
    thread::spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            let mut request = [0; 1024];
            let _request_length = stream.read(&mut request);
            let head = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                MANIFEST.len()
            );
            stream.write_all(head.as_bytes()).ok();
            stream.write_all(MANIFEST.as_bytes()).ok();
        }
    });
    Ok(url)
}

/// Adds the add-on at `url` and waits until it is done, for at most 10 s.
fn add(rows: &mut StremioRows, store: &Store, url: &str) {
    rows.add(url);
    assert_eq!(rows.value(0), "adding…");
    let deadline = Instant::now() + Duration::from_secs(10);
    while !rows.poll(store) {
        assert!(Instant::now() < deadline, "timed out after 10 s");
        thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn without_addons_there_is_only_the_add_row() {
    let rows = StremioRows::load(None);
    assert_eq!((rows.len(), rows.enabled_count()), (1, 0));
    assert_eq!(
        (rows.label(0), rows.value(0)),
        ("Add Stremio add-on".to_owned(), String::new())
    );
}

#[test]
fn an_added_addon_has_a_toggle_row_and_a_remove_row() {
    let dir = temp_dir("rows").unwrap();
    let store = Store::open_in(&dir).unwrap();
    let mut rows = StremioRows::load(Some(&store));
    assert!(!rows.take_changed());
    assert_eq!(rows.ok(0, &store), StremioOk::Entry);
    add(&mut rows, &store, "https://example.org/not-a-manifest");
    assert_eq!(rows.len(), 1, "a bad URL is not stored");
    add(&mut rows, &store, &serve_manifest().unwrap());
    let shown: Vec<(String, String)> = (0..rows.len())
        .map(|row| (rows.label(row), rows.value(row)))
        .collect();
    assert_eq!(
        shown,
        [
            ("Add Stremio add-on".to_owned(), String::new()),
            ("Example".to_owned(), "On".to_owned()),
            ("Remove Example".to_owned(), String::new()),
        ]
    );
    assert!(rows.take_changed(), "added");
    assert!(!rows.take_changed());
    assert_eq!(rows.enabled_count(), 1);
    assert_eq!(rows.ok(1, &store), StremioOk::Changed);
    assert_eq!(rows.value(1), "Off");
    assert_eq!(rows.enabled_count(), 0);
    assert!(rows.take_changed(), "turned off");
    assert_eq!(rows.ok(2, &store), StremioOk::Changed);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows.ok(5, &store), StremioOk::Stay);
    fs::remove_dir_all(dir).unwrap();
}
