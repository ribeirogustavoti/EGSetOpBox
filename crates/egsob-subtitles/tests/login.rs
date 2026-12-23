// SPDX-License-Identifier: GPL-3.0-only
//! Logging in to `OpenSubtitles`, against a local server.

mod server;

use egsob_subtitles::{OpenSubtitles, Query};

fn answer(method: &str, path: &str) -> (u16, String) {
    match (method, path) {
        ("POST", "/api/v1/login") => (200, r#"{"token":"tok","base_url":"x","status":200}"#.into()),
        ("GET", path) if path.starts_with("/api/v1/subtitles?") => (200, r#"{"data":[]}"#.into()),
        _ => (404, "{}".into()),
    }
}

fn refused(_: &str, _: &str) -> (u16, String) {
    (
        401,
        r#"{"message":"Error, invalid username/password","status":401}"#.into(),
    )
}

#[test]
fn after_logging_in_the_token_goes_with_each_request() {
    let (base, heads) = server::start(answer);
    let mut api = OpenSubtitles::new(&base, "key", "EGSetOpBox v0.11.0");
    api.login("user", "pass").unwrap();
    let query = Query {
        imdb: 1,
        episode: None,
    };
    assert_eq!(api.search(&query, &["en"]).unwrap(), []);
    let heads = heads.lock().unwrap();
    assert!(heads[0].contains(r#""username":"user""#));
    assert!(!heads[0].to_lowercase().contains("authorization"));
    assert!(
        heads[1]
            .to_lowercase()
            .contains("authorization: bearer tok")
    );
}

#[test]
fn a_refused_login_says_so_without_the_password() {
    let (base, _) = server::start(refused);
    let mut api = OpenSubtitles::new(&base, "key", "EGSetOpBox v0.11.0");
    let error = api.login("user", "secret").unwrap_err().to_string();
    assert_eq!(error, "login: status 401");
}
