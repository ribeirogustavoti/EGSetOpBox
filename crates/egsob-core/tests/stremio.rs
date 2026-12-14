// SPDX-License-Identifier: GPL-3.0-only
//! Stremio add-ons added by URL, turned on and off and removed (Chat Master D-332).

use std::fs;
use std::io::{self, Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::thread;
use std::time::{Duration, Instant};

use egsob_core::{Store, StremioAdd, remove_stremio, set_stremio_enabled};

const MANIFEST: &str =
    r#"{"id":"org.example","name":"Example","resources":["stream"],"types":["movie"]}"#;

fn temp_dir(name: &str) -> io::Result<PathBuf> {
    let dir = std::env::temp_dir().join(format!("egsob-stremio-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// Serves `body` once on a local port; the URL of `/manifest.json` on it.
fn serve_once(body: &'static str) -> io::Result<String> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let url = format!("http://{}/manifest.json", listener.local_addr()?);
    thread::spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            let mut request = [0; 1024];
            let _request_length = stream.read(&mut request);
            let head = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            stream.write_all(head.as_bytes()).ok();
            stream.write_all(body.as_bytes()).ok();
        }
    });
    Ok(url)
}

/// Polls `add` every 20 ms until it is done, for at most 10 s.
fn wait(add: &StremioAdd, store: &Store) -> bool {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        if let Some(stored) = add.poll(store) {
            return stored;
        }
        assert!(Instant::now() < deadline, "timed out after 10 s");
        thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn an_addon_is_added_by_its_manifest_url_then_turned_off_and_removed() {
    let dir = temp_dir("add").unwrap();
    let store = Store::open_in(&dir).unwrap();
    let url = serve_once(MANIFEST).unwrap();
    assert!(wait(&StremioAdd::start(&format!(" {url} ")), &store));
    let addons = store.stremio_addons().unwrap();
    assert_eq!(addons.len(), 1);
    assert_eq!(
        (addons[0].url.as_str(), addons[0].name.as_str()),
        (url.as_str(), "Example")
    );
    assert!(addons[0].enabled);
    assert!(set_stremio_enabled(&store, &addons[0], false));
    assert!(!store.stremio_addons().unwrap()[0].enabled);
    assert!(remove_stremio(&store, &addons[0]));
    assert_eq!(store.stremio_addons().unwrap(), Vec::new());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_bad_url_or_a_file_that_is_not_a_manifest_is_not_stored() {
    let dir = temp_dir("bad").unwrap();
    let store = Store::open_in(&dir).unwrap();
    assert!(!wait(
        &StremioAdd::start("https://example.org/addon"),
        &store
    ));
    let url = serve_once(r#"{"name":"No id"}"#).unwrap();
    assert!(!wait(&StremioAdd::start(&url), &store));
    assert_eq!(store.stremio_addons().unwrap(), Vec::new());
    fs::remove_dir_all(dir).unwrap();
}
