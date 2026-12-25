// SPDX-License-Identifier: GPL-3.0-only
//! Signing in to and out of the Stremio account against a local HTTP server (Chat Master
//! D-478).

mod server;

use egsob_catalog::{AccountAnswer, AuthKey, CatalogError, StremioAccount};

const LOGIN: &str = r#"{"result":{"authKey":"k-123","user":{"_id":"u1"}}}"#;

const WRONG: &str = r#"{"error":{"code":3,"message":"Wrong passphrase"}}"#;

const FORGOTTEN: &str = r#"{"error":{"code":40,"message":"Session does not exist"}}"#;

#[test]
fn a_sign_in_gives_the_session_key() {
    let (base, requests) = server::serve(vec![LOGIN.to_owned()]).unwrap();
    let account = StremioAccount::new(&format!("{base}/api/"));
    let answer = account.sign_in("viewer@example.org", "secret").unwrap();
    assert_eq!(requests.recv().unwrap(), "POST /api/login HTTP/1.1");
    assert_eq!(
        answer,
        AccountAnswer::Done(AuthKey::new("k-123".to_owned()))
    );
}

#[test]
fn a_wrong_password_is_refused_with_its_message() {
    let (base, _requests) = server::serve(vec![WRONG.to_owned()]).unwrap();
    let account = StremioAccount::new(&format!("{base}/api"));
    let answer = account.sign_in("viewer@example.org", "wrong").unwrap();
    assert_eq!(
        answer,
        AccountAnswer::Refused("Wrong passphrase".to_owned())
    );
}

#[test]
fn signing_out_a_forgotten_session_is_fine() {
    let (base, requests) = server::serve(vec![FORGOTTEN.to_owned()]).unwrap();
    let account = StremioAccount::new(&format!("{base}/api"));
    account.sign_out(&AuthKey::new("old".to_owned())).unwrap();
    assert_eq!(requests.recv().unwrap(), "POST /api/logout HTTP/1.1");
}

#[test]
fn an_answer_with_neither_result_nor_error_is_a_json_error() {
    let (base, _requests) = server::serve(vec!["{}".to_owned()]).unwrap();
    let account = StremioAccount::new(&format!("{base}/api"));
    let error = account.sign_in("viewer@example.org", "secret").unwrap_err();
    assert!(matches!(error, CatalogError::Json { .. }), "{error}");
    let text = error.to_string();
    assert!(!text.contains("viewer@example.org") && !text.contains("secret"));
}

#[test]
fn a_key_is_hidden_in_debug() {
    let key = AuthKey::new("k-123".to_owned());
    assert_eq!(format!("{key:?}"), "AuthKey(<hidden>)");
    assert_eq!(key.as_str(), "k-123");
}
