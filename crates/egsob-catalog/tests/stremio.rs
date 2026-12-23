// SPDX-License-Identifier: GPL-3.0-only
//! The Stremio add-on protocol against a local HTTP server (Chat Master D-332, D-333).

mod server;

use egsob_catalog::{StreamTarget, Stremio, TorrentTarget};

const MANIFEST: &str = r#"{"id":"org.example","version":"1.0.0","name":"Example",
 "resources":["catalog",{"name":"meta","types":["series"],"idPrefixes":["tt"]},"stream"],
 "types":["movie","series"],"idPrefixes":["tt","ex"],
 "catalogs":[{"type":"movie","id":"top","name":"Top"},
  {"type":"movie","id":"find","extra":[{"name":"search","isRequired":true}]},
  {"type":"series","id":"old","extraSupported":["search"]}]}"#;

const CATALOG: &str = r#"{"metas":[{"id":"tt1","type":"movie","name":"One","poster":"https://p/1.jpg"},
 {"id":"ex2","type":"movie","name":"Two"}]}"#;

const META: &str = r#"{"meta":{"id":"tt3","type":"series","name":"Three","releaseInfo":"2011–2019",
 "runtime":"55 min","genres":["Drama"],"description":"Story.","background":"https://b/3.jpg",
 "videos":[{"id":"tt3:1:1","title":"Pilot","season":1,"episode":1},{"id":"tt3:1:2","name":"Next","season":1,"number":2}]}}"#;

const STREAMS: &str = r#"{"streams":[{"name":"Ex","title":"1080p","url":"https://v/1.mp4"},
 {"name":"Ex","ytId":"abc"},{"infoHash":"0123","fileIdx":2,"sources":["tracker:udp://t.example:80/announce","dht:0123"],"description":"Torrent"},
 {"externalUrl":"https://site"},{"name":"nothing"}]}"#;

#[test]
fn a_manifest_url_gives_the_base_and_the_manifest() {
    assert!(Stremio::new("https://a.example/addon").is_none());
    assert!(Stremio::new("ftp://a.example/manifest.json").is_none());
    let (base, requests) = server::serve(vec![MANIFEST.to_owned()]).unwrap();
    let addon = Stremio::new(&format!("{base}/sub/manifest.json")).unwrap();
    let manifest = addon.manifest().unwrap();
    assert_eq!(requests.recv().unwrap(), "GET /sub/manifest.json HTTP/1.1");
    assert_eq!(
        (manifest.id.as_str(), manifest.name.as_str()),
        ("org.example", "Example")
    );
    let catalogs: Vec<(&str, &str, bool, bool)> = (manifest.catalogs.iter())
        .map(|c| (c.id.as_str(), c.name.as_str(), c.search, c.required))
        .collect();
    assert_eq!(
        catalogs,
        [
            ("top", "Top", false, false),
            ("find", "find", true, true),
            ("old", "old", true, false)
        ]
    );
    assert!(manifest.answers("stream", "movie", "ex9"));
    assert!(!manifest.answers("stream", "movie", "kitsu:1"));
    assert!(manifest.answers("meta", "series", "tt3"));
    assert!(!manifest.answers("meta", "movie", "tt1"));
    assert!(!manifest.answers("subtitles", "movie", "tt1"));
}

#[test]
fn a_file_that_is_not_a_manifest_is_refused() {
    let (base, _requests) = server::serve(vec![r#"{"id":"x","name":"X"}"#.to_owned()]).unwrap();
    let error = Stremio::new(&format!("{base}/manifest.json"))
        .unwrap()
        .manifest()
        .unwrap_err();
    assert!(
        error
            .to_string()
            .starts_with("manifest.json: unexpected answer"),
        "{error}"
    );
}

#[test]
fn catalogs_meta_and_streams_are_read() {
    let bodies = [CATALOG, CATALOG, META, STREAMS]
        .map(str::to_owned)
        .to_vec();
    let (base, requests) = server::serve(bodies).unwrap();
    let addon = Stremio::new(&format!("{base}/manifest.json")).unwrap();
    let titles = addon.catalog("movie", "top", None).unwrap();
    assert_eq!(
        requests.recv().unwrap(),
        "GET /catalog/movie/top.json HTTP/1.1"
    );
    assert_eq!(
        (titles[0].name.as_str(), titles[0].poster.as_deref()),
        ("One", Some("https://p/1.jpg"))
    );
    assert_eq!(
        (titles[1].id.as_str(), titles[1].poster.as_deref()),
        ("ex2", None)
    );
    addon
        .catalog("movie", "find", Some(("search", "a b/é")))
        .unwrap();
    assert_eq!(
        requests.recv().unwrap(),
        "GET /catalog/movie/find/search=a%20b%2F%C3%A9.json HTTP/1.1"
    );
    let meta = addon.meta("series", "tt3").unwrap();
    assert_eq!(
        requests.recv().unwrap(),
        "GET /meta/series/tt3.json HTTP/1.1"
    );
    assert_eq!((meta.year, meta.runtime_minutes), (Some(2011), Some(55)));
    assert_eq!((meta.overview.as_str(), meta.genres.len()), ("Story.", 1));
    let videos: Vec<(&str, &str, Option<u32>)> = (meta.videos.iter())
        .map(|v| (v.id.as_str(), v.name.as_str(), v.episode))
        .collect();
    assert_eq!(
        videos,
        [("tt3:1:1", "Pilot", Some(1)), ("tt3:1:2", "Next", Some(2))]
    );
    let streams = addon.streams("series", "tt3:1:1").unwrap();
    assert_eq!(
        requests.recv().unwrap(),
        "GET /stream/series/tt3:1:1.json HTTP/1.1"
    );
    let targets: Vec<&StreamTarget> = streams.iter().map(|s| &s.target).collect();
    assert_eq!(
        targets,
        [
            &StreamTarget::Url("https://v/1.mp4".to_owned()),
            &StreamTarget::YouTube("abc".to_owned()),
            &StreamTarget::Torrent(TorrentTarget {
                info_hash: "0123".to_owned(),
                file_index: Some(2),
                trackers: vec!["udp://t.example:80/announce".to_owned()],
            }),
            &StreamTarget::External("https://site".to_owned()),
        ]
    );
    assert_eq!(
        (streams[0].name.as_str(), streams[0].title.as_str()),
        ("Ex", "1080p")
    );
    assert_eq!(streams[2].title, "Torrent");
}

#[test]
fn subtitles_with_a_url_and_their_files() {
    let answer = r#"{"subtitles":[{"id":"1","url":"http://s/1.srt","lang":"por"},
     {"id":"2","lang":"eng"},{"id":"3","url":"http://s/3.srt","lang":"eng"}]}"#;
    let (base, requests) = server::serve(vec![answer.to_owned(), "1\nOlá\n".to_owned()]).unwrap();
    let addon = Stremio::new(&format!("{base}/manifest.json")).unwrap();
    let found = addon.subtitles("series", "tt3:1:2").unwrap();
    assert_eq!(
        requests.recv().unwrap(),
        "GET /subtitles/series/tt3:1:2.json HTTP/1.1"
    );
    let langs: Vec<(&str, &str)> = (found.iter())
        .map(|s| (s.id.as_str(), s.lang.as_str()))
        .collect();
    assert_eq!(langs, [("1", "por"), ("3", "eng")]);
    let text = addon.subtitle_file(&format!("{base}/files/1.srt")).unwrap();
    assert_eq!(text, "1\nOlá\n");
}
