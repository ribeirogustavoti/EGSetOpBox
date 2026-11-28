// SPDX-License-Identifier: GPL-3.0-only
//! The test list: the file shipped in the image, and parse errors.

use std::path::Path;

use egsob_core::{TestItem, load_test_media, parse_test_media};

/// The list that the KIWI overlay installs as `/etc/egsob/test-media.toml`.
const SHIPPED: &str = include_str!("../../../os/kiwi/root/etc/egsob/test-media.toml");

#[test]
fn the_shipped_list_has_the_three_test_items_in_order() {
    let items = parse_test_media(SHIPPED).unwrap();
    let urls: Vec<&str> = items.iter().map(|item| item.url.as_str()).collect();
    assert_eq!(
        urls,
        [
            "https://mirrors.mit.edu/kodi/demo-files/BBB/bbb_sunflower_1080p_30fps_normal.mp4",
            "https://ireplay.tv/test/blender.m3u8",
            "/srv/egsob-media/bbb_sunflower_1080p_30fps_normal.mp4",
        ]
    );
    assert!(items.iter().all(|item| !item.title.is_empty()));
}

#[test]
fn parses_title_and_url() {
    let items = parse_test_media("[[item]]\ntitle = \"A\"\nurl = \"/srv/a.mp4\"\n").unwrap();
    let expected = TestItem {
        title: "A".to_owned(),
        url: "/srv/a.mp4".to_owned(),
    };
    assert_eq!(items, [expected]);
}

#[test]
fn rejects_a_missing_url_and_unknown_fields() {
    assert!(parse_test_media("[[item]]\ntitle = \"A\"\n").is_err());
    let unknown = "[[item]]\ntitle = \"A\"\nurl = \"/a\"\nkind = \"file\"\n";
    assert!(parse_test_media(unknown).is_err());
}

#[test]
fn rejects_an_empty_list() {
    let error = parse_test_media("item = []\n").unwrap_err();
    assert_eq!(error.to_string(), "the test list has no item");
    assert!(parse_test_media("").is_err());
}

#[test]
fn reports_a_missing_file() {
    assert!(load_test_media(Path::new("/nonexistent/test-media.toml")).is_err());
}
