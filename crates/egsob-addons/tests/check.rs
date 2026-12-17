// SPDX-License-Identifier: GPL-3.0-only
//! Checking a script before an update of its add-on is used (Chat Master D-370).

use std::fs;
use std::io;

use egsob_addons::{AddonError, ScriptCall, check_script};

fn call(name: &str, script: &str) -> io::Result<ScriptCall> {
    let folder = std::env::temp_dir().join(format!("egsob-check-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder)?;
    fs::write(folder.join("main.rhai"), script)?;
    Ok(ScriptCall {
        id: "test.check".to_owned(),
        folder,
        entry: "main.rhai".to_owned(),
        net_allow: Vec::new(),
        function: String::new(),
    })
}

fn reason(result: Result<(), AddonError>) -> String {
    match result {
        Err(AddonError::Script(reason)) => reason,
        other => panic!("expected a script error, got {other:?}"),
    }
}

#[test]
fn a_script_that_compiles_with_its_functions_passes() {
    let call = call(
        "good",
        "fn a() { b(1) }\nfn b(x) { x }\nfn c() { http_get(\"x\") }",
    )
    .unwrap();
    assert!(check_script(&call, &["a", "c"]).is_ok());
    assert!(check_script(&call, &[]).is_ok());
    fs::remove_dir_all(&call.folder).ok();
}

#[test]
fn a_missing_function_or_one_with_arguments_fails() {
    let call = call("missing", "fn a() { 1 }\nfn b(x) { x }").unwrap();
    assert_eq!(
        reason(check_script(&call, &["a", "z"])),
        "main.rhai: there is no function z()"
    );
    assert_eq!(
        reason(check_script(&call, &["b"])),
        "main.rhai: there is no function b()"
    );
    fs::remove_dir_all(&call.folder).ok();
}

#[test]
fn a_script_that_does_not_compile_fails_and_runs_nothing() {
    let call = call("broken", "fn a() { 1 +  }").unwrap();
    assert!(reason(check_script(&call, &["a"])).starts_with("main.rhai: "));
    let mut outside = call.clone();
    outside.entry = "../main.rhai".to_owned();
    assert!(matches!(
        check_script(&outside, &["a"]),
        Err(AddonError::Invalid(_))
    ));
    fs::remove_dir_all(&call.folder).ok();
}
