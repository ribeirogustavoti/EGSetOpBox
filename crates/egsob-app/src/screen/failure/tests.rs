// SPDX-License-Identifier: GPL-3.0-only
//! The journal line of an item that did not play: its title, its reason and no address.

use super::failure_line;

#[test]
fn the_line_has_the_title_and_the_reason_as_on_the_screen() {
    let cases = [
        (
            "La Une",
            "DRM-protected – not playable",
            "not playing: La Une: DRM-protected – not playable",
        ),
        (
            "Jovem Pan News",
            "yt-dlp: not live: try again at 20:00",
            "not playing: Jovem Pan News: yt-dlp: not live: try again at 20:00",
        ),
    ];
    for (title, reason, line) in cases {
        assert_eq!(failure_line(title, reason), line);
    }
}

#[test]
fn every_word_with_an_address_is_hidden_whatever_surrounds_it() {
    let cases = [
        (
            "https://example.org/live.m3u8?token=s3cret",
            "not playing: One: <address>",
        ),
        (
            "cannot open https://user:s3cret@example.org/live: timed out",
            "not playing: One: cannot open <address> timed out",
        ),
        (
            "failed (url=\"rtmp://example.org/s3cret\"), again",
            "not playing: One: failed <address> again",
        ),
        (
            "http://a.example/s3cret then\nhttp://b.example/s3cret failed",
            "not playing: One: <address> then <address> failed",
        ),
    ];
    for (reason, line) in cases {
        assert_eq!(failure_line("One", reason), line);
        assert!(!line.contains("s3cret"));
    }
}
