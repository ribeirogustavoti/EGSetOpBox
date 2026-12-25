// SPDX-License-Identifier: GPL-3.0-only
//! Licence servers: a plain URL, or one that wraps the message in JSON.

use base64::Engine;
use base64::engine::general_purpose::STANDARD;

use super::LicenceServer;
use crate::WidevineError;

const WRAPPED: &str = r#"{"url":"https://licence.example/graphql","headers":{"authorization":"token","BP-CLIENT-ID":"web"},"body":"{\"challenge\":\"{challenge}\"}","answer":"data.drm_license_v_2.license"}"#;

fn wrapped() -> LicenceServer {
    LicenceServer::parse(WRAPPED).unwrap()
}

#[test]
fn a_plain_url_takes_the_message_as_it_is() {
    let server = LicenceServer::parse("https://licence.example/widevine").unwrap();
    let expected = LicenceServer {
        url: "https://licence.example/widevine".to_owned(),
        ..LicenceServer::default()
    };
    assert_eq!(server, expected);
    assert_eq!(
        server.request(b"\x08\x01"),
        (b"\x08\x01".to_vec(), "application/octet-stream")
    );
    assert_eq!(server.licence(b"\x08\x02".to_vec()).unwrap(), b"\x08\x02");
}

#[test]
fn a_wrapped_server_takes_the_message_in_base64_with_its_headers() {
    let server = wrapped();
    assert_eq!(server.url, "https://licence.example/graphql");
    let mut headers = server.headers.clone();
    headers.sort();
    assert_eq!(
        headers,
        [
            ("BP-CLIENT-ID".to_owned(), "web".to_owned()),
            ("authorization".to_owned(), "token".to_owned()),
        ]
    );
    let (body, kind) = server.request(b"\x08\x01");
    assert_eq!(kind, "application/json");
    assert_eq!(body, br#"{"challenge":"CAE="}"#);
}

#[test]
fn the_licence_is_read_at_its_path() {
    let answer = format!(
        r#"{{"data":{{"drm_license_v_2":{{"license":"{}"}}}}}}"#,
        STANDARD.encode(b"licence")
    );
    assert_eq!(wrapped().licence(answer.into_bytes()).unwrap(), b"licence");
}

#[test]
fn an_answer_without_a_licence_gives_the_server_s_message() {
    let answer = br#"{"errors":[{"message":"Unauthorized"}],"data":null}"#;
    match wrapped().licence(answer.to_vec()) {
        Err(WidevineError::Licence(message)) => assert_eq!(message, "Unauthorized"),
        other => panic!("{other:?}"),
    }
    match wrapped().licence(br#"{"data":{}}"#.to_vec()) {
        Err(WidevineError::Licence(message)) => assert_eq!(message, "the answer has no licence"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn an_answer_that_is_not_json_says_so() {
    match wrapped().licence(b"<html>".to_vec()) {
        Err(WidevineError::Licence(message)) => assert_eq!(message, "the answer is not JSON"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn json_without_a_url_a_challenge_body_or_an_answer_is_refused() {
    for text in [
        r#"{"body":"{challenge}","answer":"license"}"#,
        r#"{"url":"https://licence.example","body":"{}","answer":"license"}"#,
        r#"{"url":"https://licence.example","body":"{challenge}"}"#,
        r#"{"url":"https://licence.example","body":"{challenge}","answer":""}"#,
        "{not json",
    ] {
        assert!(
            matches!(LicenceServer::parse(text), Err(WidevineError::Refused(_))),
            "{text}"
        );
    }
}
