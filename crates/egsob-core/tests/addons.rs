// SPDX-License-Identifier: GPL-3.0-only
//! The channels of the shipped add-ons as list items (Chat Master D-286, D-288).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use egsob_core::{Store, TestItem, TestSource, addon_channels};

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

fn temp_dir(name: &str) -> io::Result<PathBuf> {
    let dir = std::env::temp_dir().join(format!("egsob-core-addons-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("addons/test.multi"))?;
    fs::create_dir_all(dir.join("addons/test.broken"))?;
    fs::write(dir.join("addons/test.multi/manifest.toml"), MANIFEST)?;
    fs::write(dir.join("addons/test.broken/manifest.toml"), "not toml [")?;
    Ok(dir)
}

fn expected() -> Vec<TestItem> {
    vec![
        TestItem {
            title: "HLS".to_owned(),
            source: TestSource::Url("https://example.org/live.m3u8".to_owned()),
        },
        TestItem {
            title: "YouTube".to_owned(),
            source: TestSource::YouTube("@example".to_owned()),
        },
    ]
}

#[test]
fn channels_of_good_addons_become_items_without_a_store() {
    let dir = temp_dir("plain").unwrap();
    assert_eq!(addon_channels(&dir.join("addons"), None), expected());
    assert_eq!(addon_channels(&dir.join("none"), None), Vec::new());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn with_a_store_the_addons_are_recorded_and_stay_enabled() {
    let dir = temp_dir("store").unwrap();
    let store = Store::open_in(&dir).unwrap();
    assert_eq!(
        addon_channels(&dir.join("addons"), Some(&store)),
        expected()
    );
    assert_eq!(
        addon_channels(&dir.join("addons"), Some(&store)),
        expected()
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_shipped_addons_give_their_channels() {
    let items = addon_channels(Path::new(SHIPPED), None);
    let titles: Vec<_> = items.iter().map(|item| item.title.as_str()).collect();
    assert_eq!(titles, ["Blender test stream (add-on)"]);
}
