// SPDX-License-Identifier: GPL-3.0-only
//! An API 3 catalog's streams with the add-on's account: its secrets, and the session kept
//! for the next run (Chat Master D-476). `ScriptAddon::streams` runs them from the box's
//! state folder; these tests run the same steps from a temporary one.

use std::fs;
use std::path::{Path, PathBuf};

use egsob_addons::{ScriptCall, run_streams_keeping};

use super::{context, remember};
use crate::store::Store;

/// The session counts the runs.
const SCRIPT: &str = r#"
fn streams(id) {
    keep_session(session() + "+");
    [#{ url: "https://h/" + username() + "/" + password() + "/" + id + session(), name: "S" }]
}
"#;

fn call(id: &str) -> (PathBuf, ScriptCall) {
    let dir = std::env::temp_dir().join(format!("egsob-core-streams-{id}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let folder = dir.join("addons").join(id);
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("main.rhai"), SCRIPT).unwrap();
    let call = ScriptCall {
        id: id.to_owned(),
        folder,
        entry: "main.rhai".to_owned(),
        net_allow: Vec::new(),
        function: String::new(),
    };
    (dir, call)
}

/// The URL of the first stream of `title`, run as `ScriptAddon::streams` runs it.
fn first_stream(dir: &Path, call: &ScriptCall, title: &str) -> String {
    let mut context = context(dir, &call.id, "service").unwrap();
    let found = run_streams_keeping(call, &mut context, title);
    remember(&call.id, context.account, context.session);
    found.unwrap().remove(0).url
}

#[test]
fn a_catalog_s_streams_read_its_account_and_find_the_session_they_kept() {
    let (dir, call) = call("test.streams");
    let store = Store::open_in(&dir).unwrap();
    store.set_secret("service.username", "me").unwrap();
    store.set_secret("service.password", "pw").unwrap();
    assert_eq!(first_stream(&dir, &call, "t1"), "https://h/me/pw/t1+");
    assert_eq!(first_stream(&dir, &call, "t2"), "https://h/me/pw/t2++");
    store.set_secret("service.username", "you").unwrap();
    assert_eq!(first_stream(&dir, &call, "t3"), "https://h/you/pw/t3+");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_refused_account_runs_no_streams() {
    let (dir, call) = call("test.refused-streams");
    let store = Store::open_in(&dir).unwrap();
    store
        .set_secret("service.refused", "Wrong password")
        .unwrap();
    let error = context(&dir, &call.id, "service").unwrap_err();
    assert_eq!(error.to_string(), "Wrong password");
    fs::remove_dir_all(dir).unwrap();
}
