// SPDX-License-Identifier: GPL-3.0-only
//! The Stremio add-on protocol against a local HTTP server (Chat Master D-332, D-333).

mod server;

use egsob_catalog::Stremio;

const MANIFEST: &str = r#"{"id":"org.example","version":"1.0.0","name":"Example",
 "resources":["catalog",{"name":"meta","types":["series"],"idPrefixes":["tt"]},"stream"],
 "types":["movie","series"],"idPrefixes":["tt","ex"],
 "catalogs":[{"type":"movie","id":"top","name":"Top"},
  {"type":"movie","id":"find","extra":[{"name":"search","isRequired":true}]},
  {"type":"series","id":"old","extraSupported":["search"]}]}"#;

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
