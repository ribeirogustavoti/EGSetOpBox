// SPDX-License-Identifier: GPL-3.0-only
//! Add-on scripts and their limits (Chat Master D-287).

use std::fs;
use std::io;
use std::path::PathBuf;

use egsob_addons::{AddonError, ScriptCall, ScriptStream, run_resolve};

fn call(name: &str, script: &str, function: &str) -> io::Result<ScriptCall> {
    let folder = std::env::temp_dir().join(format!("egsob-script-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder)?;
    fs::write(folder.join("main.rhai"), script)?;
    Ok(ScriptCall {
        id: "test.script".to_owned(),
        folder,
        entry: "main.rhai".to_owned(),
        net_allow: Vec::new(),
        function: function.to_owned(),
    })
}

fn script_error(result: Result<ScriptStream, AddonError>) -> String {
    match result {
        Err(AddonError::Script(reason)) => reason,
        other => panic!("expected a script error, got {other:?}"),
    }
}

fn remove(folder: PathBuf) {
    fs::remove_dir_all(folder).ok();
}

#[test]
fn a_function_returns_a_url_or_a_youtube_channel() {
    let script = r#"
        fn live() { "https://example.org/" + "live.m3u8" }
        fn tube() { "yt:@example" }
    "#;
    let mut run = call("streams", script, "live").unwrap();
    assert_eq!(
        run_resolve(&run).unwrap(),
        ScriptStream::Url("https://example.org/live.m3u8".to_owned())
    );
    run.function = "tube".to_owned();
    assert_eq!(
        run_resolve(&run).unwrap(),
        ScriptStream::YouTube("@example".to_owned())
    );
    remove(run.folder);
}

#[test]
fn failures_name_the_function_or_the_file() {
    let run = call(
        "failures",
        "fn number() { 42 }\nfn boom() { throw \"no stream\" }",
        "number",
    )
    .unwrap();
    assert_eq!(script_error(run_resolve(&run)), "number returned no string");
    let boom = ScriptCall {
        function: "boom".to_owned(),
        ..run.clone()
    };
    assert!(script_error(run_resolve(&boom)).starts_with("boom: "));
    let missing = ScriptCall {
        function: "absent".to_owned(),
        ..run.clone()
    };
    assert!(script_error(run_resolve(&missing)).starts_with("absent: "));
    remove(run.folder);
}

#[test]
fn limits_eval_and_import_stop_a_script() {
    let script = "fn spin() { loop { } }\nfn grow() { let a = \"x\"; loop { a += a; } }";
    let mut run = call("limits", script, "spin").unwrap();
    assert_eq!(script_error(run_resolve(&run)), "spin: Too many operations");
    run.function = "grow".to_owned();
    assert_eq!(
        script_error(run_resolve(&run)),
        "grow: Length of string too large"
    );
    fs::write(run.folder.join("main.rhai"), "fn e() { eval(\"1\") }").unwrap();
    assert!(script_error(run_resolve(&run)).contains("'eval' is disabled"));
    fs::write(
        run.folder.join("main.rhai"),
        "import \"x\" as x;\nfn e() { 1 }",
    )
    .unwrap();
    assert!(script_error(run_resolve(&run)).contains("'import' is a reserved keyword"));
    remove(run.folder);
}

#[test]
fn the_entry_must_be_a_file_in_the_folder() {
    let run = call("entry", "fn f() { \"x\" }", "f").unwrap();
    let outside = ScriptCall {
        entry: "../main.rhai".to_owned(),
        ..run.clone()
    };
    assert!(matches!(run_resolve(&outside), Err(AddonError::Invalid(_))));
    remove(run.folder);
}

#[test]
fn http_reaches_only_https_hosts_in_net_allow() {
    let script = r#"
        fn plain() { http_get("http://example.org/") }
        fn other() { http_get("https://other.example/", #{ "Accept": "text/plain" }) }
        fn post() { http_post("https://other.example/", "body") }
    "#;
    let mut run = call("http", script, "plain").unwrap();
    run.net_allow = vec!["example.org".to_owned()];
    assert!(script_error(run_resolve(&run)).contains("only HTTPS is allowed"));
    run.function = "other".to_owned();
    assert!(script_error(run_resolve(&run)).contains("host other.example is not in net_allow"));
    run.function = "post".to_owned();
    assert!(script_error(run_resolve(&run)).contains("host other.example is not in net_allow"));
    remove(run.folder);
}
