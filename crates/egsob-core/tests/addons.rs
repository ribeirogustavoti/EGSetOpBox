// SPDX-License-Identifier: GPL-3.0-only
//! The channels of the shipped add-ons as list items (Chat Master D-286, D-288).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

use egsob_core::{LiveResolve, Store, Stream, TestItem, TestSource, addon_channels};

/// The add-ons the image ships (Chat Master D-284).
const SHIPPED: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../os/kiwi/root/usr/share/egsob/addons"
);

const MANIFEST: &str = r#"
[addon]
id = "test.multi"
name = "Multi"
version = "1.0.0"
api = 1

[[channel]]
name = "HLS"
url = "https://example.org/live.m3u8"

[[channel]]
name = "Scripted"
resolve = "live"

[[channel]]
name = "YouTube"
youtube = "@example"

[script]
entry = "main.rhai"
"#;

const SCRIPT: &str = r#"fn live() { "https://example.org/scripted.m3u8" }"#;

fn temp_dir(name: &str) -> io::Result<PathBuf> {
    let dir = std::env::temp_dir().join(format!("egsob-core-addons-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("addons/test.multi"))?;
    fs::create_dir_all(dir.join("addons/test.broken"))?;
    fs::write(dir.join("addons/test.multi/manifest.toml"), MANIFEST)?;
    fs::write(dir.join("addons/test.broken/manifest.toml"), "not toml [")?;
    fs::write(dir.join("addons/test.multi/main.rhai"), SCRIPT)?;
    Ok(dir)
}

fn titles(items: &[TestItem]) -> Vec<&str> {
    items.iter().map(|item| item.title.as_str()).collect()
}

/// Waits for `resolve` to finish, at most 10 s.
fn wait(resolve: &LiveResolve) -> Option<Result<Stream, String>> {
    for _ in 0..1000 {
        if let Some(result) = resolve.poll() {
            return Some(result.map_err(|error| error.to_string()));
        }
        thread::sleep(Duration::from_millis(10));
    }
    None
}

#[test]
fn channels_of_good_addons_become_items_without_a_store() {
    let dir = temp_dir("plain").unwrap();
    let items = addon_channels(&dir.join("addons"), None);
    assert_eq!(titles(&items), ["HLS", "Scripted", "YouTube"]);
    assert_eq!(
        items[0].source,
        TestSource::Url("https://example.org/live.m3u8".to_owned())
    );
    assert_eq!(items[2].source, TestSource::YouTube("@example".to_owned()));
    assert_eq!(addon_channels(&dir.join("none"), None), Vec::new());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn with_a_store_the_addons_are_recorded_and_stay_enabled() {
    let dir = temp_dir("store").unwrap();
    let store = Store::open_in(&dir).unwrap();
    let first = addon_channels(&dir.join("addons"), Some(&store));
    assert_eq!(titles(&first), ["HLS", "Scripted", "YouTube"]);
    assert_eq!(addon_channels(&dir.join("addons"), Some(&store)), first);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_shipped_addons_give_their_channels() {
    let items = addon_channels(Path::new(SHIPPED), None);
    let titles: Vec<_> = items.iter().map(|item| item.title.as_str()).collect();
    assert_eq!(
        titles,
        [
            "Blender test stream (add-on)",
            "Blender test stream (script)"
        ]
    );
}

#[test]
fn a_script_channel_resolves_when_it_plays() {
    let dir = temp_dir("script").unwrap();
    let items = addon_channels(&dir.join("addons"), None);
    let TestSource::Script(script) = &items[1].source else {
        panic!("not a script channel: {:?}", items[1].source);
    };
    let stream = Stream {
        video: "https://example.org/scripted.m3u8".to_owned(),
        audio: None,
    };
    assert_eq!(wait(&LiveResolve::start_script(script)), Some(Ok(stream)));
    fs::write(
        dir.join("addons/test.multi/main.rhai"),
        "fn live() { throw \"down\" }",
    )
    .unwrap();
    let failed = wait(&LiveResolve::start_script(script));
    assert!(
        matches!(&failed, Some(Err(reason)) if reason.starts_with("add-on test.multi: live: "))
    );
    fs::remove_dir_all(dir).unwrap();
}
