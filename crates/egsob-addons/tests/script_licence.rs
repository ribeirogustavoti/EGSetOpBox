// SPDX-License-Identifier: GPL-3.0-only
//! A protected stream's licence server as a map (Chat Master D-476).

use std::fs;
use std::io;

use egsob_addons::{AddonError, Context, ScriptCall, run_script};
use serde_json::{Value, json};

const SCRIPT: &str = r#"
    fn wrapped() {
        #{
            manifest: "https://h/a.mpd",
            licence: #{
                url: "https://h/graphql",
                headers: #{ authorization: "token", "BP-CLIENT-ID": "web" },
                body: `{"query":"q","variables":{"license_challenge":"{challenge}"}}`,
                answer: "data.drm_license_v_2",
            },
        }
    }
    fn bare() {
        #{
            manifest: "https://h/a.mpd",
            licence: #{ url: "https://h/graphql", body: `{"c":"{challenge}"}`, answer: "data.l" },
        }
    }
    fn no_challenge() {
        #{
            manifest: "https://h/a.mpd",
            licence: #{ url: "https://h/graphql", body: `{"c":"x"}`, answer: "data.l" },
        }
    }
    fn no_answer() {
        #{
            manifest: "https://h/a.mpd",
            licence: #{ url: "https://h/graphql", body: `{"c":"{challenge}"}` },
        }
    }
    fn plain() {
        #{
            manifest: "https://h/a.mpd",
            licence: #{ url: "http://h/graphql", body: `{"c":"{challenge}"}`, answer: "data.l" },
        }
    }
    fn plain_url() { #{ manifest: "https://h/a.mpd", licence: "http://h/wv" } }
    fn spaced_url() { #{ manifest: "https://h/a.mpd", licence: "https://h/w v" } }
"#;

fn call(name: &str) -> io::Result<ScriptCall> {
    let folder = std::env::temp_dir().join(format!("egsob-licence-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder)?;
    fs::write(folder.join("main.rhai"), SCRIPT)?;
    Ok(ScriptCall {
        id: "test.licence".to_owned(),
        folder,
        entry: "main.rhai".to_owned(),
        net_allow: Vec::new(),
        function: name.to_owned(),
    })
}

fn licence(name: &str) -> Result<Option<String>, AddonError> {
    let run = call(name).map_err(|source| AddonError::Io {
        path: std::env::temp_dir(),
        source,
    })?;
    let resolved = run_script(&run, &Context::default());
    fs::remove_dir_all(&run.folder).ok();
    resolved.stream.map(|_| resolved.licence)
}

fn refused(name: &str) -> String {
    match licence(name) {
        Err(AddonError::Script(reason)) => reason,
        other => panic!("expected a script error, got {other:?}"),
    }
}

#[test]
fn a_licence_map_is_one_line_of_json() {
    let line = licence("wrapped").unwrap().unwrap();
    assert!(!line.contains('\n'));
    let value: Value = serde_json::from_str(&line).unwrap();
    assert_eq!(
        value,
        json!({
            "url": "https://h/graphql",
            "headers": { "authorization": "token", "BP-CLIENT-ID": "web" },
            "body": r#"{"query":"q","variables":{"license_challenge":"{challenge}"}}"#,
            "answer": "data.drm_license_v_2",
        })
    );
}

#[test]
fn a_licence_map_may_have_no_headers() {
    let line = licence("bare").unwrap().unwrap();
    let value: Value = serde_json::from_str(&line).unwrap();
    assert_eq!(value["headers"], json!({}));
    assert_eq!(value["answer"], "data.l");
}

#[test]
fn a_licence_map_needs_a_challenge_an_answer_and_https() {
    assert_eq!(
        refused("no_challenge"),
        "no_challenge: licence has no body with {challenge}"
    );
    assert_eq!(refused("no_answer"), "no_answer: licence has no answer");
    assert_eq!(refused("plain"), "plain: licence is not an HTTPS URL");
}

#[test]
fn a_licence_url_must_be_https_without_spaces() {
    assert_eq!(
        refused("plain_url"),
        "plain_url: licence is not an HTTPS URL"
    );
    assert_eq!(
        refused("spaced_url"),
        "spaced_url: licence is not an HTTPS URL"
    );
}
