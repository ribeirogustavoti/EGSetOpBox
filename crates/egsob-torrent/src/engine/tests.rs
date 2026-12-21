// SPDX-License-Identifier: GPL-3.0-only

use super::{TorrentRequest, magnet, pick};

fn files() -> Vec<(String, u64)> {
    vec![
        ("film.en.srt".to_owned(), 140),
        ("film.mp4".to_owned(), 276_134_947),
        ("poster.jpg".to_owned(), 310_380),
    ]
}

#[test]
fn the_largest_file_plays_when_none_is_named() {
    assert_eq!(pick(&files(), None), Some(1));
}

#[test]
fn the_named_file_plays() {
    assert_eq!(pick(&files(), Some(2)), Some(2));
}

#[test]
fn a_file_that_is_not_there_is_none() {
    assert_eq!(pick(&files(), Some(3)), None);
    assert_eq!(pick(&[], None), None);
}

#[test]
fn the_magnet_link_names_the_hash_and_the_trackers() {
    let request = TorrentRequest {
        info_hash: "dd8255ecdc7ca55fb0bbf81323d87062db1f6d1c".to_owned(),
        file_index: None,
        trackers: vec!["udp://tracker.example:1337/announce".to_owned()],
        peers: Vec::new(),
    };
    assert_eq!(
        magnet(&request),
        "magnet:?xt=urn:btih:dd8255ecdc7ca55fb0bbf81323d87062db1f6d1c\
         &tr=udp://tracker.example:1337/announce"
    );
}
