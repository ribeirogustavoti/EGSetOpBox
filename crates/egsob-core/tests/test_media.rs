// SPDX-License-Identifier: GPL-3.0-only
//! The test list: the file shipped in the image, URL and channel items, and parse errors.

use std::path::Path;

use egsob_core::{TestItem, TestSource, load_test_media, parse_test_media};

/// The list that the KIWI overlay installs as `/etc/egsob/test-media.toml`.
const SHIPPED: &str = include_str!("../../../os/kiwi/root/etc/egsob/test-media.toml");

#[test]
fn the_shipped_list_has_the_four_test_items_in_order() {
    let items = parse_test_media(SHIPPED).unwrap();
    let sources: Vec<&TestSource> = items.iter().map(|item| &item.source).collect();
    assert_eq!(
        sources,
        [
            &TestSource::Url(
                "https://mirrors.mit.edu/kodi/demo-files/BBB/bbb_sunflower_1080p_30fps_normal.mp4"
                    .to_owned()
            ),
            &TestSource::Url("https://ireplay.tv/test/blender.m3u8".to_owned()),
            &TestSource::Url("/srv/egsob-media/bbb_sunflower_1080p_30fps_normal.mp4".to_owned()),
            &TestSource::YouTube("@euronewspt".to_owned()),
        ]
    );
    assert!(items.iter().all(|item| !item.title.is_empty()));
}

#[test]
fn parses_title_and_url() {
    let items = parse_test_media("[[item]]\ntitle = \"A\"\nurl = \"/srv/a.mp4\"\n").unwrap();
    let expected = TestItem {
        title: "A".to_owned(),
        source: TestSource::Url("/srv/a.mp4".to_owned()),
    };
    assert_eq!(items, [expected]);
}

#[test]
fn parses_a_youtube_item() {
    let items = parse_test_media("[[item]]\ntitle = \"L\"\nyoutube = \"@live\"\n").unwrap();
    assert_eq!(items[0].source, TestSource::YouTube("@live".to_owned()));
}

#[test]
fn rejects_an_item_with_both_or_neither_source() {
    let both = "[[item]]\ntitle = \"A\"\nurl = \"/a\"\nyoutube = \"@a\"\n";
    let error = parse_test_media(both).unwrap_err();
    assert_eq!(
        error.to_string(),
        "test item \"A\": give exactly one of url and youtube"
    );
    assert!(parse_test_media("[[item]]\ntitle = \"A\"\n").is_err());
}

#[test]
fn rejects_unknown_fields() {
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
