// SPDX-License-Identifier: GPL-3.0-only
//! The manifest of a live stream.

use egsob_widevine::live::{is_live, representations};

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
