// SPDX-License-Identifier: GPL-3.0-only
//! An API 3 add-on's catalog, details and streams (Chat Master D-470).

use std::fs;
use std::io;

use egsob_addons::{
    AddonError, Context, ScriptCall, ScriptStreamItem, ScriptTitle, ScriptVideo, run_catalog,
    run_meta, run_streams,
};

const SCRIPT: &str = r#"
    fn catalog(id) {
        if id == "none" { throw #{ reason: "No titles today" } }
        [
            #{ id: "p1", name: "One " + id, poster: "https://img.example/1.jpg" },
            #{ id: "s1", name: "Series", poster: "http://img.example/2.jpg", kind: "series" },
        ]
    }
    fn meta(id) {
        #{
            id: id, name: "Series", kind: "series", overview: "About it",
            background: "https://img.example/wide.jpg", year: 2024, runtime_minutes: 52,
            genres: ["Documentary", "History"],
            videos: [
                #{ id: "e1", name: "First", episode: 1 },
                #{ id: "e2", name: "Second", season: 2, episode: 3 },
            ],
        }
    }
    fn streams(id) {
        if id == "number" { return 42; }
        [
            #{ url: "https://cdn.example/" + id + ".m3u8", name: "Example", title: "720p" },
            #{ url: "http://cdn.example/plain.m3u8", name: "Plain" },
            #{ name: "No URL" },
        ]
    }
"#;

fn call(name: &str) -> io::Result<ScriptCall> {
    let folder = std::env::temp_dir().join(format!("egsob-titles-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder)?;
    fs::write(folder.join("main.rhai"), SCRIPT)?;
    Ok(ScriptCall {
        id: "test.titles".to_owned(),
        folder,
        entry: "main.rhai".to_owned(),
        net_allow: Vec::new(),
        function: String::new(),
    })
}

#[test]
fn a_catalog_gives_its_titles() {
    let run = call("catalog").unwrap();
    let titles = run_catalog(&run, &Context::default(), "docs").unwrap();
    assert_eq!(
        titles,
        vec![
            ScriptTitle {
                id: "p1".to_owned(),
                name: "One docs".to_owned(),
                poster: Some("https://img.example/1.jpg".to_owned()),
                series: false,
            },
            ScriptTitle {
                id: "s1".to_owned(),
                name: "Series".to_owned(),
                poster: None,
                series: true,
            },
        ]
    );
    match run_catalog(&run, &Context::default(), "none") {
        Err(AddonError::Told { reason, refused }) => {
            assert_eq!((reason.as_str(), refused), ("No titles today", false));
        }
        other => panic!("expected a told reason, got {other:?}"),
    }
    fs::remove_dir_all(run.folder).ok();
}

#[test]
fn a_meta_gives_details_and_episodes() {
    let run = call("meta").unwrap();
    let meta = run_meta(&run, &Context::default(), "s1").unwrap();
    assert_eq!(meta.title.id, "s1");
    assert!(meta.title.series);
    assert_eq!(meta.overview, "About it");
    assert_eq!(
        meta.background.as_deref(),
        Some("https://img.example/wide.jpg")
    );
    assert_eq!((meta.year, meta.runtime_minutes), (Some(2024), Some(52)));
    assert_eq!(meta.genres, vec!["Documentary", "History"]);
    assert_eq!(
        meta.videos,
        vec![
            ScriptVideo {
                id: "e1".to_owned(),
                name: "First".to_owned(),
                season: 1,
                episode: 1,
            },
            ScriptVideo {
                id: "e2".to_owned(),
                name: "Second".to_owned(),
                season: 2,
                episode: 3,
            },
        ]
    );
    fs::remove_dir_all(run.folder).ok();
}

#[test]
fn streams_keep_only_https_urls() {
    let run = call("streams").unwrap();
    assert_eq!(
        run_streams(&run, &Context::default(), "e1").unwrap(),
        vec![ScriptStreamItem {
            url: "https://cdn.example/e1.m3u8".to_owned(),
            name: "Example".to_owned(),
            title: "720p".to_owned(),
        }]
    );
    match run_streams(&run, &Context::default(), "number") {
        Err(AddonError::Script(reason)) => {
            assert_eq!(reason, "streams did not return an array");
        }
        other => panic!("expected a script error, got {other:?}"),
    }
    fs::remove_dir_all(run.folder).ok();
}
