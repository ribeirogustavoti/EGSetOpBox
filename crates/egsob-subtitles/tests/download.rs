// SPDX-License-Identifier: GPL-3.0-only
//! Logging in to `OpenSubtitles` and downloading, against a local server.

mod server;

use egsob_subtitles::{Download, OpenSubtitles};

/// The file the download link points to.
const FILE: &str = "1\n00:00:01,000 --> 00:00:02,000\nOlá\n";

fn answer(method: &str, path: &str) -> (u16, String) {
    match (method, path) {
        ("POST", "/api/v1/login") => (200, r#"{"token":"tok","base_url":"x","status":200}"#.into()),
        ("POST", "/api/v1/download") => (200, LINK.into()),
        ("GET", "/files/1.srt") => (200, FILE.into()),
        _ => (404, "{}".into()),
    }
}

/// A download answer pointing at this server's file.
const LINK: &str = r#"{"link":"http://{server}/files/1.srt","file_name":"1.srt","requests":1,
    "remaining":4,"message":"","reset_time":"","reset_time_utc":""}"#;

fn limit(method: &str, path: &str) -> (u16, String) {
    match (method, path) {
        ("POST", "/api/v1/download") => (
            406,
            r#"{"requests":6,"remaining":-1,"message":"You have downloaded your allowed 5 subtitles for 24h","reset_time":"07 hours","reset_time_utc":"2026-12-24T13:03:15.000Z"}"#.into(),
        ),
        _ => (404, "{}".into()),
    }
}

#[test]
fn logs_in_and_downloads_the_file_with_the_token() {
    let (base, heads) = server::start(answer);
    let mut api = OpenSubtitles::new(&base, "key", "EGSetOpBox v0.11.0");
    api.login("user", "pass").unwrap();
    assert_eq!(api.download(1).unwrap(), Download::File(FILE.to_owned()));
    let heads = heads.lock().unwrap();
    assert!(heads[0].contains(r#""password":"pass""#));
    assert!(
        heads[1]
            .to_lowercase()
            .contains("authorization: bearer tok")
    );
    assert!(heads[1].contains(r#"{"file_id":1}"#));
}

#[test]
fn a_used_up_quota_says_when_it_comes_back() {
    let (base, _) = server::start(limit);
    let api = OpenSubtitles::new(&base, "key", "EGSetOpBox v0.11.0");
    assert_eq!(
        api.download(7).unwrap(),
        Download::Limit("2026-12-24T13:03:15.000Z".to_owned())
    );
}

#[test]
fn a_refused_login_never_shows_the_password() {
    let (base, _) = server::start(limit);
    let mut api = OpenSubtitles::new(&base, "key", "EGSetOpBox v0.11.0");
    let error = api.login("user", "hunter2").unwrap_err().to_string();
    assert_eq!(error, "login: status 404");
}
