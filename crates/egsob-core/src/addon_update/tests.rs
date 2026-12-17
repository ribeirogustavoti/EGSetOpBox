// SPDX-License-Identifier: GPL-3.0-only

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use egsob_resolver::AddonRelease;

use super::{AddonDirs, UPDATED_STAMP, update_addons};

const SCRIPT: &str = r#"fn one() { "https://example.org/a.m3u8" }"#;
const DOWN: &str = r#"fn one() { throw #{ reason: "down" } }"#;

fn manifest(version: &str, hosts: &str) -> String {
    format!(
        "[addon]\nid = \"x.tv\"\nname = \"X\"\nversion = \"{version}\"\napi = 2\n\n\
         [[channel]]\nname = \"One\"\nresolve = \"one\"\n\n[script]\nentry = \"main.rhai\"\n\
         net_allow = [{hosts}]\naccount = \"x\"\ntest = \"one\"\n"
    )
}

fn write(folder: &Path, version: &str, hosts: &str, script: &str) -> io::Result<()> {
    fs::create_dir_all(folder)?;
    fs::write(folder.join("manifest.toml"), manifest(version, hosts))?;
    fs::write(folder.join("main.rhai"), script)
}

/// The box's folders under a new temporary folder, with the image's `x.tv` 1.0.0.
fn dirs(name: &str) -> io::Result<(PathBuf, AddonDirs)> {
    let root =
        std::env::temp_dir().join(format!("egsob-addon-update-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let dirs = AddonDirs {
        image: root.join("image"),
        updates: root.join("updates"),
        staging: root.join("new"),
        previous: root.join("previous"),
    };
    write(&dirs.image.join("x.tv"), "1.0.0", "\"a.example\"", SCRIPT)?;
    Ok((root, dirs))
}

fn release(version: &str) -> AddonRelease {
    AddonRelease {
        id: "x.tv".to_owned(),
        version: version.to_owned(),
        file: format!("x.tv-{version}.zip"),
        sha256: "0".repeat(64),
    }
}

/// A fetch that writes the package `version` with `hosts` and `script`.
fn package(
    version: &'static str,
    hosts: &'static str,
    script: &'static str,
) -> impl Fn(&AddonRelease, &Path) -> Result<(), String> {
    move |_, dest| write(dest, version, hosts, script).map_err(|error| error.to_string())
}

fn version_in(folder: &Path) -> String {
    let text = fs::read_to_string(folder.join("x.tv/manifest.toml")).unwrap_or_default();
    text.lines()
        .find_map(|line| line.strip_prefix("version = "))
        .unwrap_or_default()
        .trim_matches('"')
        .to_owned()
}

#[test]
fn a_newer_good_copy_is_put_in_place_and_the_one_before_kept() {
    let (root, dirs) = dirs("install").unwrap();
    let fetch = package("1.1.0", "\"a.example\"", SCRIPT);
    let done = update_addons(&dirs, &[release("1.1.0")], &fetch, "device");
    assert_eq!(done.as_deref(), Ok("x.tv 1.1.0 installed"));
    assert_eq!(version_in(&dirs.updates), "1.1.0");
    assert!(dirs.updates.join(UPDATED_STAMP).exists());
    let fetch = package("1.2.0", "\"a.example\"", SCRIPT);
    let done = update_addons(&dirs, &[release("1.2.0")], &fetch, "device");
    assert_eq!(done.as_deref(), Ok("x.tv 1.2.0 installed"));
    assert_eq!(version_in(&dirs.updates), "1.2.0");
    assert_eq!(version_in(&dirs.previous), "1.1.0");
    fs::remove_dir_all(root).ok();
}

#[test]
fn an_index_without_a_newer_version_changes_nothing() {
    let (root, dirs) = dirs("same").unwrap();
    let never = |_: &AddonRelease, _: &Path| Err("fetched".to_owned());
    for index in [vec![release("1.0.0")], vec![release("0.9.0")], Vec::new()] {
        let done = update_addons(&dirs, &index, &never, "device");
        assert_eq!(done.as_deref(), Ok("up to date"));
    }
    assert!(!dirs.updates.exists());
    fs::remove_dir_all(root).ok();
}

#[test]
fn a_refused_copy_or_a_failed_download_leaves_the_one_in_use() {
    let (root, dirs) = dirs("refuse").unwrap();
    let fetch = package("1.1.0", "\"a.example\", \"b.example\"", SCRIPT);
    let done = update_addons(&dirs, &[release("1.1.0")], &fetch, "device");
    assert_eq!(
        done,
        Err(
            "x.tv 1.1.0: not installed: it adds the host b.example; that needs a new image"
                .to_owned()
        )
    );
    let failed = |_: &AddonRelease, _: &Path| Err("SHA-256 of x.tv.zip does not match".to_owned());
    let done = update_addons(&dirs, &[release("1.1.0")], &failed, "device");
    assert_eq!(
        done,
        Err("x.tv 1.1.0: SHA-256 of x.tv.zip does not match".to_owned())
    );
    assert!(!dirs.updates.join("x.tv").exists());
    assert_eq!(fs::read_dir(&dirs.staging).map_or(0, Iterator::count), 0);
    fs::remove_dir_all(root).ok();
}

#[test]
fn a_failed_test_waits_when_the_copy_in_use_fails_it_too() {
    let (root, dirs) = dirs("wait").unwrap();
    write(&dirs.image.join("x.tv"), "1.0.0", "\"a.example\"", DOWN).unwrap();
    let fetch = package("1.1.0", "\"a.example\"", DOWN);
    let done = update_addons(&dirs, &[release("1.1.0")], &fetch, "device");
    assert_eq!(
        done,
        Err("x.tv 1.1.0: not installed yet, tried again tomorrow: test one: down".to_owned())
    );
    fs::remove_dir_all(root).ok();
}
