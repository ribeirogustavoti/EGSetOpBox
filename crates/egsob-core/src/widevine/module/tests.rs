// SPDX-License-Identifier: GPL-3.0-only
//! The module's files, with texts in place of Google's module and licence (Chat Master D-350).

use std::fs;
use std::path::PathBuf;

use super::ModuleFiles;

/// Files in an empty directory of their own.
fn files(name: &str) -> ModuleFiles {
    let dir = std::env::temp_dir().join(format!("egsob-widevine-{name}-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    ModuleFiles {
        module: dir.join("module.so"),
    }
}

/// A new module with the content `text`.
fn new_module(files: &ModuleFiles, text: &str) -> PathBuf {
    let new = files.module.with_extension("so.new");
    fs::write(&new, text).unwrap();
    new
}

#[test]
fn the_licence_is_asked_until_the_module_is_there() {
    let files = files("first");
    assert!(files.needs_licence());
    let new = new_module(&files, "one");
    assert!(files.needs_licence());
    files.put(&new, "ab", "You may not.").unwrap();
    assert!(!files.needs_licence() && !new.exists());
    assert_eq!(fs::read_to_string(&files.module).unwrap(), "one");
    assert_eq!(fs::read_to_string(files.licence()).unwrap(), "You may not.");
    assert_eq!(fs::read_to_string(files.hash()).unwrap(), "ab\n");
    fs::remove_dir_all(files.module.parent().unwrap()).unwrap();
}

#[test]
fn a_changed_licence_is_asked_again_and_the_old_module_is_kept() {
    let files = files("again");
    (files.put(&new_module(&files, "one"), "ab", "You may not.")).unwrap();
    fs::write(files.new_licence(), "You must not.").unwrap();
    assert!(files.needs_licence());
    (files.put(&new_module(&files, "two"), "cd", "You must not.")).unwrap();
    assert!(!files.needs_licence());
    let previous = files.module.with_extension("so.previous");
    assert_eq!(fs::read_to_string(previous).unwrap(), "one");
    fs::remove_dir_all(files.module.parent().unwrap()).unwrap();
}
