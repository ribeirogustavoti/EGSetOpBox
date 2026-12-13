// SPDX-License-Identifier: GPL-3.0-only
//! Reading an add-ons folder (Chat Master D-286).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use egsob_addons::{AddonError, MANIFEST, load_dir};

fn temp_dir(name: &str) -> io::Result<PathBuf> {
    let dir = std::env::temp_dir().join(format!("egsob-addons-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

fn write_addon(dir: &Path, folder: &str, manifest: &str) -> io::Result<()> {
    fs::create_dir_all(dir.join(folder))?;
    fs::write(dir.join(folder).join(MANIFEST), manifest)
}

fn manifest(id: &str) -> String {
    format!(
        "[addon]\nid = \"{id}\"\nname = \"N\"\nversion = \"1.0.0\"\napi = 1\n\
         [[channel]]\nname = \"C\"\nurl = \"https://a.b/c\"\n"
    )
}

#[test]
fn good_addons_load_in_folder_order_and_bad_ones_say_why() {
    let dir = temp_dir("mixed").unwrap();
    write_addon(&dir, "b.second", &manifest("b.second")).unwrap();
    write_addon(&dir, "a.first", &manifest("a.first")).unwrap();
    write_addon(&dir, "c.broken", "[addon").unwrap();
    write_addon(&dir, "d.other", &manifest("d.renamed")).unwrap();
    fs::create_dir_all(dir.join("e.empty")).unwrap();
    fs::write(dir.join("notes.txt"), "not an add-on").unwrap();
    let loaded = load_dir(&dir).unwrap();
    let ids: Vec<_> = loaded.addons.iter().map(|m| m.addon.id.as_str()).collect();
    assert_eq!(ids, ["a.first", "b.second"]);
    let failures: Vec<_> = loaded.failures.iter().map(|(f, _)| f.as_str()).collect();
    assert_eq!(failures, ["c.broken", "d.other", "e.empty"]);
    assert!(matches!(loaded.failures[0].1, AddonError::Toml(_)));
    assert_eq!(
        loaded.failures[1].1.to_string(),
        "id \"d.renamed\" is not its folder's name"
    );
    assert!(matches!(loaded.failures[2].1, AddonError::Io { .. }));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_missing_folder_has_no_addons() {
    let dir = temp_dir("missing").unwrap().join("none");
    let loaded = load_dir(&dir).unwrap();
    assert!(loaded.addons.is_empty() && loaded.failures.is_empty());
}
