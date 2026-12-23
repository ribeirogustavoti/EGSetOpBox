// SPDX-License-Identifier: GPL-3.0-only
//! Searching `OpenSubtitles` against a local server.

mod server;

use egsob_subtitles::{OpenSubtitles, Query};

/// Two subtitles, the second downloaded more, the first with two files.
const FOUND: &str = r#"{"total_count":2,"data":[
  {"id":"1","type":"subtitle","attributes":{"language":"en","release":"Film.2010.720p",
    "download_count":10,"hearing_impaired":false,"files":[{"file_id":11},{"file_id":12}]}},
  {"id":"2","type":"subtitle","attributes":{"language":"pt-BR","release":"Film.2010.1080p",
    "download_count":99,"hearing_impaired":true,"files":[{"file_id":21,"file_name":"x.srt"}]}}
]}"#;

fn answer(_method: &str, path: &str) -> (u16, String) {
    match path {
        "/api/v1/subtitles?imdb_id=1254207&languages=en,pt-br" => (200, FOUND.to_owned()),
        _ => (404, "{}".to_owned()),
    }
}

#[test]
fn finds_every_file_most_downloaded_first_and_sends_the_key() {
    let (base, heads) = server::start(answer);
    let api = OpenSubtitles::new(&base, "the-key", "EGSetOpBox v0.11.0");
    let query = Query {
        imdb: 1_254_207,
        episode: None,
    };
    let found = api.search(&query, &["pt-BR", "en"]).unwrap();
    let ids: Vec<u64> = found.iter().map(|f| f.file_id).collect();
    assert_eq!(ids, [21, 11, 12]);
    assert_eq!(found[0].language, "pt-BR");
    assert!(found[0].hearing_impaired);
    assert_eq!(found[1].release, "Film.2010.720p");
    let head = heads.lock().unwrap()[0].to_lowercase();
    assert!(head.contains("api-key: the-key"));
    assert!(head.contains("user-agent: egsetopbox v0.11.0"));
}

#[test]
fn a_refused_search_is_an_error_without_the_key() {
    let (base, _) = server::start(answer);
    let api = OpenSubtitles::new(&base, "secret-key", "EGSetOpBox v0.11.0");
    let query = Query {
        imdb: 1,
        episode: None,
    };
    let error = api.search(&query, &["en"]).unwrap_err().to_string();
    assert!(error.starts_with("subtitles:"), "{error}");
    assert!(!error.contains("secret-key"));
}
