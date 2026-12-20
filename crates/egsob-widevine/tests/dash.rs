// SPDX-License-Identifier: GPL-3.0-only
//! The streams chosen from a DASH manifest.

use egsob_widevine::dash::choose_streams;

const BASE: &str = "https://example.org/film/dash.mpd?token=1";

/// One representation, with its file named after `id`.
fn representation(id: &str, attributes: &str) -> String {
    format!(
        r#"<Representation id="{id}" {attributes}><BaseURL>{id}.mp4</BaseURL>
        <SegmentBase indexRange="101-200"><Initialization range="0-100"/></SegmentBase>
        </Representation>"#
    )
}

fn manifest(sets: &[(&str, String)]) -> String {
    let sets: Vec<String> = (sets.iter())
        .map(|(attributes, inner)| format!("<AdaptationSet {attributes}>{inner}</AdaptationSet>"))
        .collect();
    format!("<MPD><Period>{}</Period></MPD>", sets.concat())
}

fn film() -> Vec<(&'static str, String)> {
    let videos = [
        representation("low", r#"codecs="avc1.4d401f" height="480" bandwidth="9""#),
        representation("full", r#"codecs="avc1.640028" height="818" bandwidth="5""#),
        representation(
            "huge",
            r#"codecs="avc1.640033" height="1636" bandwidth="20""#,
        ),
        representation("other", r#"codecs="vp09.00" height="818" bandwidth="50""#),
    ];
    vec![
        (r#"contentType="video""#, videos.concat()),
        (
            r#"lang="en" codecs="mp4a.40.2""#,
            representation("en", r#"bandwidth="1""#),
        ),
        (
            r#"lang="fr" codecs="mp4a.40.2""#,
            representation("fr", r#"bandwidth="2""#),
        ),
        (
            r#"lang="en""#,
            representation("en2", r#"codecs="mp4a.40.2" bandwidth="3""#),
        ),
    ]
}

#[test]
fn the_best_playable_video_and_the_first_language_are_chosen() {
    let streams = choose_streams(&manifest(&film()), BASE).unwrap();
    assert_eq!(streams.video.url, "https://example.org/film/full.mp4");
    assert_eq!(
        (streams.video.init, streams.video.index),
        ((0, 100), (101, 200))
    );
    assert_eq!(streams.audio.url, "https://example.org/film/en2.mp4");
}

#[test]
fn an_absolute_file_url_is_kept() {
    let text = manifest(&film()).replace("full.mp4", "https://cdn.example/full.mp4");
    let streams = choose_streams(&text, BASE).unwrap();
    assert_eq!(streams.video.url, "https://cdn.example/full.mp4");
}

#[test]
fn a_manifest_without_playable_streams_is_an_error() {
    let only = |range: std::ops::Range<usize>| {
        let error = choose_streams(&manifest(&film()[range]), BASE).unwrap_err();
        error.to_string()
    };
    assert_eq!(
        only(0..1),
        "the channel's stream cannot be read (no AAC audio that the box plays)"
    );
    assert_eq!(
        only(1..4),
        "the channel's stream cannot be read (no H.264 video that the box plays)"
    );
    let templates = manifest(&film()).replace("SegmentBase", "SegmentTemplate");
    assert!(choose_streams(&templates, BASE).is_err());
    let damaged = manifest(&film()).replace("101-200", "200-101");
    assert!(choose_streams(&damaged, BASE).is_err());
    assert!(choose_streams("<MPD><Period></MPD>", BASE).is_err());
}
