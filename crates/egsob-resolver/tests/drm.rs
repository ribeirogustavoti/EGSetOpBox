// SPDX-License-Identifier: GPL-3.0-only
//! DRM detection in HLS and DASH manifests (no network).

use egsob_resolver::{Manifest, dash_has_drm, hls_first_variant, hls_has_drm};

#[test]
fn only_http_manifests_are_checked() {
    assert_eq!(
        Manifest::of("https://a.tld/live/index.m3u8"),
        Some(Manifest::Hls)
    );
    assert_eq!(
        Manifest::of("HTTP://a.tld/x.M3U8?token=1"),
        Some(Manifest::Hls)
    );
    assert_eq!(
        Manifest::of("https://a.tld/dash/manifest.mpd#t=0"),
        Some(Manifest::Dash)
    );
    assert_eq!(Manifest::of("https://a.tld/video.mp4"), None);
    assert_eq!(Manifest::of("https://a.tld/x.m3u8.html"), None);
    assert_eq!(Manifest::of("/srv/media/index.m3u8"), None);
}

#[test]
fn hls_drm_needs_a_sample_aes_method_or_a_drm_key_format() {
    let widevine = "#EXTM3U\n#EXT-X-KEY:METHOD=SAMPLE-AES-CTR,URI=\"data:x\",KEYFORMAT=\"urn:uuid:edef8ba9-79d6-4ace-a3c8-27dcd51d21ed\"\n";
    let fairplay = "#EXTM3U\n#EXT-X-SESSION-KEY:METHOD=SAMPLE-AES,URI=\"skd://k\",KEYFORMAT=\"com.apple.streamingkeydelivery\"\n";
    let playready = "#EXT-X-KEY:URI=\"k\",KEYFORMAT=\"com.microsoft.playready\",METHOD=X\n";
    let aes = "#EXTM3U\n#EXT-X-KEY:METHOD=AES-128,URI=\"https://a.tld/key\"\n#EXTINF:4,\ns1.ts\n";
    let clear = "#EXTM3U\n#EXT-X-KEY:METHOD=NONE\n#EXTINF:4,\ns1.ts\n";
    assert!(hls_has_drm(widevine));
    assert!(hls_has_drm(fairplay));
    assert!(hls_has_drm(playready));
    assert!(!hls_has_drm(aes));
    assert!(!hls_has_drm(clear));
    assert!(!hls_has_drm(
        "#EXTM3U\n#EXT-X-SOMETHING:KEYFORMAT=\"com.widevine.alpha\"\n"
    ));
}

#[test]
fn the_first_variant_of_a_master_playlist_is_made_absolute() {
    let master = "#EXTM3U\n#EXT-X-MEDIA:TYPE=AUDIO,URI=\"a.m3u8\"\n#EXT-X-STREAM-INF:BANDWIDTH=1\n\nv1/index.m3u8\n#EXT-X-STREAM-INF:BANDWIDTH=2\nv2.m3u8\n";
    let base = "https://a.tld/live/master.m3u8?token=1";
    assert_eq!(
        hls_first_variant(master, base).as_deref(),
        Some("https://a.tld/live/v1/index.m3u8")
    );
    let rooted = master.replace("v1/index.m3u8", "/other/v1.m3u8");
    assert_eq!(
        hls_first_variant(&rooted, base).as_deref(),
        Some("https://a.tld/other/v1.m3u8")
    );
    let absolute = master.replace("v1/index.m3u8", "https://b.tld/v.m3u8");
    assert_eq!(
        hls_first_variant(&absolute, base).as_deref(),
        Some("https://b.tld/v.m3u8")
    );
    assert_eq!(
        hls_first_variant("#EXTM3U\n#EXTINF:4,\ns1.ts\n", base),
        None
    );
}

#[test]
fn a_variant_s_dot_segments_are_resolved() {
    let master =
        "#EXTM3U\n#EXT-X-STREAM-INF:BANDWIDTH=1\n../../../5/news/news/hd/./chunks.m3u8?s=2\n";
    let base = "https://a.tld/hls/live/5/news/news/playlist.m3u8?token=1";
    assert_eq!(
        hls_first_variant(master, base).as_deref(),
        Some("https://a.tld/hls/live/5/news/news/hd/chunks.m3u8?s=2")
    );
}

#[test]
fn dash_drm_is_a_content_protection_other_than_mp4_protection() {
    let widevine = r#"<MPD><Period><AdaptationSet>
<ContentProtection value="cenc" schemeIdUri="urn:mpeg:dash:mp4protection:2011"/>
<ContentProtection schemeIdUri="urn:uuid:edef8ba9-79d6-4ace-a3c8-27dcd51d21ed"><cenc:pssh>x</cenc:pssh></ContentProtection>
</AdaptationSet></Period></MPD>"#;
    let cenc_only = r#"<MPD><ContentProtection schemeIdUri="urn:mpeg:dash:mp4protection:2011" value="cenc"/></MPD>"#;
    assert!(dash_has_drm(widevine));
    assert!(!dash_has_drm(cenc_only));
    assert!(!dash_has_drm("<MPD><Period/></MPD>"));
}
