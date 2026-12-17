// SPDX-License-Identifier: GPL-3.0-only
//! An add-on's downloaded update takes the place of the image's copy when it is newer
//! (Chat Master D-369).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use std::time::{Duration, SystemTime};

use egsob_core::{AddonFacts, AddonUpdates, LoadedAddons};

fn manifest(id: &str, version: &str, channel: &str) -> String {
    format!(
        "[addon]\nid = \"{id}\"\nname = \"{id}\"\nversion = \"{version}\"\napi = 1\n\n\
         [[channel]]\nname = \"{channel}\"\nurl = \"https://example.org/{channel}.m3u8\"\n"
    )
}

fn write(dir: &Path, id: &str, text: &str) -> io::Result<()> {
    fs::create_dir_all(dir.join(id))?;
    fs::write(dir.join(id).join("manifest.toml"), text)
}

fn temp_dir(name: &str) -> io::Result<PathBuf> {
    let dir =
        std::env::temp_dir().join(format!("egsob-core-updates-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let image = dir.join("image");
    write(&image, "a.newer", &manifest("a.newer", "1.0.0", "old-a"))?;
    write(&image, "b.same", &manifest("b.same", "1.2.0", "old-b"))?;
    write(&image, "c.broken", &manifest("c.broken", "1.0.0", "old-c"))?;
    write(&image, "d.older", &manifest("d.older", "2.0.0", "old-d"))?;
    let updates = dir.join("updates");
    write(&updates, "a.newer", &manifest("a.newer", "1.1.0", "new-a"))?;
    write(&updates, "b.same", &manifest("b.same", "1.2.0", "new-b"))?;
    write(&updates, "c.broken", "not toml [")?;
    write(&updates, "d.older", &manifest("d.older", "1.9.0", "new-d"))?;
    write(&updates, "e.extra", &manifest("e.extra", "1.0.0", "new-e"))?;
    Ok(dir)
}

fn names(addons: &LoadedAddons) -> Vec<String> {
    (addons.channels(None).into_iter())
        .map(|item| item.title)
        .collect()
}

#[test]
fn only_a_newer_good_update_of_a_shipped_add_on_is_used() {
    let dir = temp_dir("pick").unwrap();
    let updates = dir.join("updates");
    let addons = LoadedAddons::load_updated(&dir.join("image"), Some(&updates), None);
    assert_eq!(names(&addons), ["new-a", "old-b", "old-c", "old-d"]);
    let ids: Vec<&str> = addons.names().map(|(id, _)| id).collect();
    assert_eq!(ids, ["a.newer", "b.same", "c.broken", "d.older"]);
    fs::remove_dir_all(dir).ok();
}

#[test]
fn without_updates_or_with_a_missing_folder_the_image_is_used() {
    let dir = temp_dir("none").unwrap();
    let image = dir.join("image");
    let old = ["old-a", "old-b", "old-c", "old-d"];
    assert_eq!(names(&LoadedAddons::load(&image, None)), old);
    let missing = dir.join("missing");
    assert_eq!(
        names(&LoadedAddons::load_updated(&image, Some(&missing), None)),
        old
    );
    fs::remove_dir_all(dir).ok();
}

#[test]
fn a_new_stamp_tells_that_an_update_was_put_in_place() {
    let dir = temp_dir("stamp").unwrap();
    let updates = dir.join("updates");
    let stamp = updates.join("updated");
    fs::write(&stamp, "a.newer").unwrap();
    let mut watch = AddonUpdates::watch(&updates);
    assert!(!watch.changed(), "a stamp from before does not count");
    let later = SystemTime::now() + Duration::from_secs(5);
    fs::File::options()
        .write(true)
        .open(&stamp)
        .unwrap()
        .set_modified(later)
        .unwrap();
    assert!(watch.changed());
    assert!(!watch.changed());
    let mut empty = AddonUpdates::watch(&dir.join("missing"));
    assert!(!empty.changed());
    fs::remove_dir_all(dir).ok();
}

#[test]
fn an_add_on_page_shows_its_version_and_account() {
    let dir = temp_dir("facts").unwrap();
    let account = "[addon]\nid = \"f.account\"\nname = \"F\"\nversion = \"1.0.0\"\napi = 2\n\n\
                   [[channel]]\nname = \"F\"\nresolve = \"f\"\n\n[script]\nentry = \"m.rhai\"\n\
                   account = \"f\"\naccount_label = \"E-mail\"\n";
    write(&dir.join("image"), "f.account", account).unwrap();
    let addons = LoadedAddons::load_updated(&dir.join("image"), Some(&dir.join("updates")), None);
    assert_eq!(
        addons.facts(0),
        Some(AddonFacts {
            id: "a.newer".to_owned(),
            name: "a.newer".to_owned(),
            version: "1.1.0".to_owned(),
            updated: true,
            account: None,
            account_label: "User name".to_owned(),
        })
    );
    let image = addons.facts(1).unwrap();
    assert_eq!((image.version.as_str(), image.updated), ("1.2.0", false));
    let with_account = addons.facts(4).unwrap();
    assert_eq!(with_account.account.as_deref(), Some("f"));
    assert_eq!(with_account.account_label, "E-mail");
    assert_eq!(addons.facts(5), None);
    fs::remove_dir_all(dir).ok();
}
