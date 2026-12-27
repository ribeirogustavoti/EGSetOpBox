// SPDX-License-Identifier: GPL-3.0-only
//! Loaded add-ons, their names and their channels as list items (Chat Master D-286 … D-289).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

use egsob_core::{
    AddonSummary, LiveResolve, LoadedAddons, Store, Stream, TestItem, TestSource, channel_list,
};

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
    let addons = LoadedAddons::load(&dir.join("addons"), None);
    assert_eq!(
        addons.names().collect::<Vec<_>>(),
        [("test.multi", "Multi")]
    );
    let items = addons.channels(None);
    assert_eq!(titles(&items), ["HLS", "Scripted", "YouTube"]);
    assert_eq!(
        items[0].source,
        TestSource::Url("https://example.org/live.m3u8".to_owned())
    );
    assert_eq!(items[2].source, TestSource::YouTube("@example".to_owned()));
    let none = LoadedAddons::load(&dir.join("none"), None);
    assert_eq!((none.names().count(), none.channels(None)), (0, Vec::new()));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn with_a_store_the_addons_are_recorded_and_can_be_disabled() {
    let dir = temp_dir("store").unwrap();
    let store = Store::open_in(&dir).unwrap();
    let addons = LoadedAddons::load(&dir.join("addons"), Some(&store));
    assert_eq!(store.addon_enabled("test.multi").unwrap(), Some(true));
    assert_eq!(addons.enabled_count(Some(&store)), 1);
    let first = addons.channels(Some(&store));
    assert_eq!(titles(&first), ["HLS", "Scripted", "YouTube"]);
    store.set_addon_enabled("test.multi", false).unwrap();
    assert_eq!(addons.channels(Some(&store)), Vec::new());
    assert_eq!(addons.enabled_count(Some(&store)), 0);
    assert_eq!(addons.enabled_count(None), 1);
    let again = LoadedAddons::load(&dir.join("addons"), Some(&store));
    assert_eq!(store.addon_enabled("test.multi").unwrap(), Some(false));
    assert_eq!(again.channels(Some(&store)), Vec::new());
    assert_eq!(again.channels(None), first);
    store.set_addon_enabled("test.multi", true).unwrap();
    assert_eq!(addons.channels(Some(&store)), first);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_shipped_addons_give_their_numbered_channels() {
    let addons = LoadedAddons::load(Path::new(SHIPPED), None);
    let channels = channel_list(&addons, None);
    let numbered: Vec<_> = (channels.iter())
        .map(|channel| {
            (
                channel.number,
                channel.name.as_str(),
                channel.group.as_str(),
            )
        })
        .collect();
    assert_eq!(
        numbered,
        [
            (1, "Brasil Paralelo", "Português"),
            (2, "Euronews em Português", "Português"),
            (3, "Jovem Pan News", "Português"),
            (4, "Revista Oeste", "Português"),
            (5, "RTP Mundo", "Português"),
            (6, "RTP Notícias", "Português"),
            (7, "Euronews Français", "Français"),
            (8, "France 24 Français", "Français"),
            (9, "La Trois", "Français"),
            (10, "La Une", "Français"),
            (11, "Tipik", "Français"),
            (12, "TV5Monde", "Français"),
            (13, "DW English", "English"),
            (14, "Euronews English", "English"),
            (15, "France 24 English", "English"),
            (16, "Sky News", "English"),
            (17, "Rai News 24", "Italiano")
        ]
    );
    let protected: Vec<bool> = (channels.iter())
        .map(|channel| channel.source.uses_widevine())
        .collect();
    assert_eq!(protected[..8], [false; 8]);
    assert_eq!(protected[8..11], [true, true, true]);
    assert!(protected[11..].iter().all(|protected| !protected));
    assert_eq!(addons.guide_channels().len(), 15);
}

#[test]
fn the_shipped_addons_give_two_addons_with_catalogs() {
    let addons = LoadedAddons::load(Path::new(SHIPPED), None);
    assert_eq!(addons.script_catalogs(None).len(), 2);
}

#[test]
fn a_script_channel_resolves_when_it_plays() {
    let dir = temp_dir("script").unwrap();
    let items = LoadedAddons::load(&dir.join("addons"), None).channels(None);
    let TestSource::Script(script) = &items[1].source else {
        panic!("not a script channel: {:?}", items[1].source);
    };
    let stream = Stream {
        video: "https://example.org/scripted.m3u8".to_owned(),
        ..Stream::default()
    };
    assert_eq!(wait(&LiveResolve::start_script(script)), Some(Ok(stream)));
    fs::write(
        dir.join("addons/test.multi/main.rhai"),
        r#"fn live() { #{ url: "https://example.org/scripted.m3u8", user_agent: "Mozilla/5.0" } }"#,
    )
    .unwrap();
    let Some(Ok(stream)) = wait(&LiveResolve::start_script(script)) else {
        panic!("the script with headers did not resolve");
    };
    assert_eq!(stream.video, "https://example.org/scripted.m3u8");
    assert_eq!(stream.headers.user_agent.as_deref(), Some("Mozilla/5.0"));
    assert_eq!(stream.headers.referer, None);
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

#[test]
fn with_one_of_two_addons_disabled_one_is_counted() {
    let dir = temp_dir("count").unwrap();
    fs::create_dir_all(dir.join("addons/test.other")).unwrap();
    let other = MANIFEST.replace("test.multi", "test.other");
    fs::write(dir.join("addons/test.other/manifest.toml"), other).unwrap();
    fs::write(dir.join("addons/test.other/main.rhai"), SCRIPT).unwrap();
    let store = Store::open_in(&dir).unwrap();
    let addons = LoadedAddons::load(&dir.join("addons"), Some(&store));
    assert_eq!(addons.enabled_count(Some(&store)), 2);
    store.set_addon_enabled("test.other", false).unwrap();
    assert_eq!(addons.enabled_count(Some(&store)), 1);
    assert_eq!(addons.enabled_count(None), 2);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_summary_has_the_description_the_version_and_the_number_of_channels() {
    let dir = temp_dir("summary").unwrap();
    fs::create_dir_all(dir.join("addons/test.other")).unwrap();
    let other = r#"
[addon]
id = "test.other"
name = "Other"
version = "2.3.0"
api = 1
description = "One channel of news"

[[channel]]
name = "HLS"
url = "https://example.org/live.m3u8"
"#;
    fs::write(dir.join("addons/test.other/manifest.toml"), other).unwrap();
    let addons = LoadedAddons::load(&dir.join("addons"), None);
    let names: Vec<&str> = addons.names().map(|(_, name)| name).collect();
    assert_eq!(names, ["Multi", "Other"]);
    let multi = AddonSummary {
        description: String::new(),
        version: "1.0.0".to_owned(),
        channels: 3,
    };
    let other = AddonSummary {
        description: "One channel of news".to_owned(),
        version: "2.3.0".to_owned(),
        channels: 1,
    };
    assert_eq!(addons.summary(0), Some(multi));
    assert_eq!(addons.summary(1), Some(other));
    assert_eq!(addons.summary(2), None);
    fs::remove_dir_all(dir).unwrap();
}
