// SPDX-License-Identifier: GPL-3.0-only
//! The manifest of a live stream.

use egsob_widevine::live::{Representation, choose, is_live, representations};

const MANIFEST: &str = r#"<MPD type="dynamic"><Period><BaseURL>dash/</BaseURL>
<AdaptationSet contentType="video"><SegmentTemplate timescale="600" initialization="x-$RepresentationID$.dash" media="x-$RepresentationID$-$Time$.dash">
<SegmentTimeline><S t="1000" d="10" r="2"/><S d="4"/></SegmentTimeline></SegmentTemplate>
<Representation id="video=1" bandwidth="1" height="720" codecs="avc1.64001F"></Representation>
</AdaptationSet></Period></MPD>"#;

#[test]
fn reads_a_timeline() {
    assert!(is_live(MANIFEST));
    let found = representations(MANIFEST, "https://h/a.isml/.mpd?token=1").unwrap();
    let video = &found[0];
    assert_eq!((video.height, video.timescale), (720, 600));
    assert_eq!(
        video.segments,
        [(1000, 10), (1010, 10), (1020, 10), (1030, 4)]
    );
    let url = video.url(&video.media, 1030);
    assert_eq!(url, "https://h/a.isml/dash/x-video=1-1030.dash");
    assert_eq!(video.micros(1200), 2_000_000);
    let endless = MANIFEST.replace("r=\"2\"", "r=\"999999\"");
    assert!(representations(&endless, "https://h/a").is_err());
}

#[test]
fn chooses_the_best_video_and_the_first_language() {
    let stream = |id: &str, codecs: &str, language: &str, height, bandwidth| Representation {
        id: id.to_owned(),
        codecs: codecs.to_owned(),
        language: language.to_owned(),
        height,
        bandwidth,
        segments: vec![(0, 1)],
        ..Representation::default()
    };
    let streams = [
        stream("540", "avc1.64001F", "", 540, 2),
        stream("720", "avc1.64001F", "", 720, 3),
        stream("2160", "avc1.640033", "", 2160, 9),
        stream("fr", "mp4a.40.2", "fr", 0, 128),
        stream("qaa", "mp4a.40.2", "qaa", 0, 192),
        stream("text", "wvtt", "fr", 0, 1),
    ];
    let [video, audio] = choose(&streams).unwrap();
    assert_eq!((video.id.as_str(), audio.id.as_str()), ("720", "fr"));
    assert!(choose(&streams[..3]).is_err());
    assert!(choose(&streams[3..]).is_err());
}
