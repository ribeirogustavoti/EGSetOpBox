// SPDX-License-Identifier: GPL-3.0-only
//! Add-on scripts with an account: the session kept between runs, and a refused account that
//! is not used again until it is typed again.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

use egsob_core::{LiveResolve, LoadedAddons, Store, TestSource};

const MANIFEST: &str = r#"
[addon]
id = "ID"
name = "Service"
version = "1.0.0"
api = 2

[[channel]]
name = "One"
resolve = "one"

[script]
entry = "main.rhai"
account = "service"
"#;

/// The session counts the runs; the password `bad` is refused.
const SCRIPT: &str = r#"
fn one() {
    if username() == "" { throw #{ reason: "Add an account" }; }
    keep_session(session() + "+");
    if password() == "bad" { throw #{ reason: "Refused " + session(), refused: true }; }
    "https://h/" + username() + session() + "?" + device_id()
}
"#;

fn dirs(id: &str) -> io::Result<PathBuf> {
    let dir = std::env::temp_dir().join(format!("egsob-core-account-{id}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("addons").join(id))?;
    let addon = dir.join("addons").join(id);
    fs::write(addon.join("manifest.toml"), MANIFEST.replace("ID", id))?;
    fs::write(addon.join("main.rhai"), SCRIPT)?;
    Ok(dir)
}

/// What channel `One` gives: its URL or the reason there is none.
fn play(dir: &Path) -> String {
    let items = LoadedAddons::load(&dir.join("addons"), None).channels(None);
    let TestSource::Script(script) = &items[0].source else {
        panic!("not a script channel");
    };
    let resolve = LiveResolve::start_script_in(dir, script);
    for _ in 0..1000 {
        if let Some(result) = resolve.poll() {
            return result.map_or_else(|error| error.to_string(), |stream| stream.video);
        }
        thread::sleep(Duration::from_millis(10));
    }
    panic!("no result in 10 s");
}

#[test]
fn the_session_and_the_device_stay_and_a_new_account_starts_afresh() {
    let dir = dirs("test.session").unwrap();
    let store = Store::open_in(&dir).unwrap();
    assert_eq!(play(&dir), "Add an account");
    store.set_secret("service.username", "me").unwrap();
    store.set_secret("service.password", "good").unwrap();
    let first = play(&dir);
    let (url, device) = first.split_once('?').unwrap();
    assert_eq!((url, device.len()), ("https://h/me+", 32));
    assert_eq!(play(&dir), format!("https://h/me++?{device}"));
    store.set_secret("service.username", "you").unwrap();
    assert_eq!(play(&dir), format!("https://h/you+?{device}"));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_refused_account_is_not_tried_again_until_it_is_typed_again() {
    let dir = dirs("test.refused").unwrap();
    let store = Store::open_in(&dir).unwrap();
    store.set_secret("service.username", "me").unwrap();
    store.set_secret("service.password", "bad").unwrap();
    assert_eq!(play(&dir), "Refused +");
    // A second run would say `Refused ++`.
    assert_eq!(play(&dir), "Refused +");
    store.set_secret("service.password", "bad").unwrap();
    assert_eq!(play(&dir), "Refused ++");
    store.set_secret("service.password", "good").unwrap();
    assert!(play(&dir).starts_with("https://h/me+?"));
    fs::remove_dir_all(dir).unwrap();
}
