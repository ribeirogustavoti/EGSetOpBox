// SPDX-License-Identifier: GPL-3.0-only
//! Reading the answer of Google's update service.

use egsob_resolver::{WidevinePackage, parse_widevine_answer};

const SHA256: &str = "7D50bcc578487d50bcc578487d50bcc578487d50bcc578487d50bcc578487d50";

/// An answer as the service gives it, shortened.
fn answer() -> String {
    format!(
        r#")]}}'
{{"response":{{"server":"prod","app":[{{"status":"ok","updatecheck":{{"status":"ok",
"urls":{{"url":[{{"codebase":"http://a.example/wv/"}},{{"codebase":"https://b.example/wv/"}}]}},
"manifest":{{"version":"4.10.1.0","packages":{{"package":[{{"name":"module.crx3",
"size":20046647,"hash_sha256":"{SHA256}"}}]}}}}}}}}]}}}}"#
    )
}

#[test]
fn the_package_is_read_with_its_https_address() {
    let package = WidevinePackage {
        version: "4.10.1.0".to_owned(),
        url: "https://b.example/wv/module.crx3".to_owned(),
        size: 20_046_647,
        sha256: SHA256.to_lowercase(),
    };
    assert_eq!(parse_widevine_answer(&answer()), Some(package));
}

#[test]
fn an_answer_without_a_safe_package_gives_none() {
    for (from, to) in [
        ("https://b", "http://b"),
        (SHA256, "7d50"),
        ("20046647", "\"big\""),
        ("packages", "nothing"),
        ("{", ""),
    ] {
        assert_eq!(parse_widevine_answer(&answer().replace(from, to)), None);
    }
    let none = r#"{"response":{"app":[{"updatecheck":{"status":"noupdate"}}]}}"#;
    assert_eq!(parse_widevine_answer(none), None);
}
