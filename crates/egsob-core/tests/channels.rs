// SPDX-License-Identifier: GPL-3.0-only
//! The channel list: numbers, groups and the test items (Chat Master D-305).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use egsob_core::{Channel, LoadedAddons, Store, TEST_GROUP, TestItem, TestSource, channel_list};

/// Writes an add-on `id` with `channels` (TOML `[[channel]]` tables) under `dir`.
fn write_addon(dir: &Path, id: &str, channels: &str) -> io::Result<()> {
    fs::create_dir_all(dir.join(id))?;
    let manifest = format!(
        "[addon]\nid = \"{id}\"\nname = \"Add-on {id}\"\nversion = \"1.0.0\"\napi = 1\n{channels}"
    );
    fs::write(dir.join(id).join("manifest.toml"), manifest)
}

fn temp_dir(name: &str) -> io::Result<PathBuf> {
    let dir =
        std::env::temp_dir().join(format!("egsob-core-channels-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    write_addon(
        &dir,
        "a.news",
        "[[channel]]\nname = \"One\"\nurl = \"https://a/1\"\nnumber = 1\ngroup = \"News\"\n\
         [[channel]]\nname = \"Five\"\nurl = \"https://a/5\"\nnumber = 5\ngroup = \"News\"\n",
    )?;
    write_addon(
        &dir,
        "b.more",
        "[[channel]]\nname = \"Again one\"\nurl = \"https://b/1\"\nnumber = 1\n\
         [[channel]]\nname = \"Plain\"\nurl = \"https://b/2\"\n",
    )?;
    Ok(dir)
}

fn test_item(title: &str) -> TestItem {
    TestItem {
        title: title.to_owned(),
        source: TestSource::Url(format!("/srv/{title}.mp4")),
    }
}

fn summary(channels: &[Channel]) -> Vec<(u32, &str, &str, Option<&str>)> {
    (channels.iter())
        .map(|channel| {
            let addon = channel.addon.as_deref();
            (
                channel.number,
                channel.name.as_str(),
                channel.group.as_str(),
                addon,
            )
        })
        .collect()
}

#[test]
fn channels_keep_free_numbers_and_the_rest_follow_the_highest() {
    let dir = temp_dir("numbers").unwrap();
    let addons = LoadedAddons::load(&dir, None);
    let tests = vec![test_item("bbb"), test_item("hls")];
    let channels = channel_list(tests, &addons, None);
    assert_eq!(
        summary(&channels),
        [
            (1, "One", "News", Some("a.news")),
            (5, "Five", "News", Some("a.news")),
            (6, "Again one", "Add-on b.more", Some("b.more")),
            (7, "Plain", "Add-on b.more", Some("b.more")),
            (901, "bbb", TEST_GROUP, None),
            (902, "hls", TEST_GROUP, None),
        ]
    );
    assert!(channels.iter().all(|channel| !channel.favourite));
    assert_eq!(
        channels[4].source,
        TestSource::Url("/srv/bbb.mp4".to_owned())
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn test_items_skip_numbers_add_ons_took() {
    let dir = temp_dir("high").unwrap();
    write_addon(
        &dir,
        "c.high",
        "[[channel]]\nname = \"High\"\nurl = \"https://c/1\"\nnumber = 901\n",
    )
    .unwrap();
    let addons = LoadedAddons::load(&dir, None);
    let channels = channel_list(vec![test_item("bbb")], &addons, None);
    let numbers: Vec<u32> = channels.iter().map(|channel| channel.number).collect();
    assert_eq!(numbers, [1, 5, 901, 902, 903, 904]);
    assert_eq!(channels[5].name, "bbb");
    let none = channel_list(Vec::new(), &LoadedAddons::default(), None);
    assert_eq!(none, Vec::new());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn with_a_store_favourites_survive_a_new_list_and_a_disabled_addon() {
    let dir = temp_dir("store").unwrap();
    let state = temp_dir("store-state").unwrap();
    let store = Store::open_in(&state).unwrap();
    let addons = LoadedAddons::load(&dir, Some(&store));
    let channels = channel_list(vec![test_item("bbb")], &addons, Some(&store));
    store.set_favourite(&channels[1], true).unwrap();
    assert!(store.set_favourite(&channels[4], true).is_err());
    let again = channel_list(Vec::new(), &addons, Some(&store));
    let favourites: Vec<&str> = (again.iter().filter(|channel| channel.favourite))
        .map(|channel| channel.name.as_str())
        .collect();
    assert_eq!(favourites, ["Five"]);
    store.set_addon_enabled("a.news", false).unwrap();
    assert_eq!(channel_list(Vec::new(), &addons, Some(&store)).len(), 2);
    store.set_addon_enabled("a.news", true).unwrap();
    let back = channel_list(Vec::new(), &addons, Some(&store));
    assert!(back[1].favourite);
    assert!(!channel_list(Vec::new(), &addons, None)[1].favourite);
    fs::remove_dir_all(dir).unwrap();
    fs::remove_dir_all(state).unwrap();
}
