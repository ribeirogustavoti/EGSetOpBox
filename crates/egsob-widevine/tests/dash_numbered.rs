// SPDX-License-Identifier: GPL-3.0-only
//! The streams of a DASH manifest whose files are numbered by a `SegmentTemplate`.

use egsob_widevine::dash::{Numbered, choose_streams};

const BASE: &str = "https://example.org/film/dash.mpd?token=1";

/// A film with its templates on the adaptation sets; `duration` is the `MPD`'s attribute.
fn manifest(duration: &str) -> String {
    format!(
        r#"<MPD type="static" {duration}><Period>
        <AdaptationSet contentType="video" codecs="avc1.640028">
          <SegmentTemplate timescale="90000" duration="270270" startNumber="1"
            initialization="$RepresentationID$/init.mp4" media="$RepresentationID$/$Number$.m4s"/>
          <Representation id="v720" height="720" bandwidth="3000000"/>
          <Representation id="v1080" height="1080" bandwidth="6000000"/>
          <Representation id="v1440" height="1440" bandwidth="9000000"/>
        </AdaptationSet>
        <AdaptationSet contentType="audio" lang="pt" codecs="mp4a.40.2">
          <SegmentTemplate timescale="48000" duration="96000" startNumber="1"
            initialization="$RepresentationID$/init.mp4" media="$RepresentationID$/$Number$.m4s"/>
          <Representation id="a128" bandwidth="128000"></Representation>
        </AdaptationSet>
        </Period></MPD>"#
    )
}

#[test]
fn an_adaptation_set_template_numbers_the_files_of_each_stream() {
    let text = manifest(r#"mediaPresentationDuration="PT1H2M55.275S""#);
    let streams = choose_streams(&text, BASE).expect("streams");
    assert_eq!(
        streams.video.numbered,
        Some(Numbered {
            init: "https://example.org/film/v1080/init.mp4".to_owned(),
            media: "https://example.org/film/v1080/$Number$.m4s".to_owned(),
            first: 1,
            count: 1258,
        })
    );
    assert_eq!(
        streams.audio.numbered,
        Some(Numbered {
            init: "https://example.org/film/a128/init.mp4".to_owned(),
            media: "https://example.org/film/a128/$Number$.m4s".to_owned(),
            first: 1,
            count: 1888,
        })
    );
}

#[test]
fn without_a_duration_no_stream_is_chosen() {
    assert!(choose_streams(&manifest(""), BASE).is_err());
}
