// SPDX-License-Identifier: GPL-3.0-only
//! The checks of a new copy of an add-on (Chat Master D-370).

use std::error::Error;
use std::fs;
use std::path::PathBuf;

use egsob_addons::{AddonCopy, Manifest, Verdict, check_copy, parse_manifest};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

const HEAD: &str = "[addon]\nid = \"x.tv\"\nname = \"X\"\nversion = \"1.0.0\"\napi = 2\n\n\
                    [[channel]]\nname = \"One\"\nresolve = \"one\"\n\n[script]\nentry = \"main.rhai\"\n";

const GOOD: &str = r#"fn one() { "https://example.org/a.m3u8" }"#;
const DOWN: &str = r#"fn one() { throw #{ reason: "the service does not answer" } }"#;
const ACCOUNT: &str = "net_allow = [\"a.example\"]\naccount = \"x\"\ntest = \"one\"\n";

/// A copy in its own folder: `script_rest` ends the `[script]` table, `rhai` is the script.
fn copy(name: &str, script_rest: &str, rhai: &str) -> Result<(Manifest, PathBuf)> {
    let folder = std::env::temp_dir().join(format!("egsob-check-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder)?;
    fs::write(folder.join("main.rhai"), rhai)?;
    Ok((parse_manifest(&format!("{HEAD}{script_rest}"))?, folder))
}

/// The verdict on `new` (`[script]` rest, script), with the image's manifest `image` and the
/// copy in use `current`, in folders named after `name`.
fn verdict(name: &str, image: &str, current: (&str, &str), new: (&str, &str)) -> Result<Verdict> {
    let (image, _) = copy(&format!("{name}-image"), image, GOOD)?;
    let (current_manifest, current_folder) =
        copy(&format!("{name}-current"), current.0, current.1)?;
    let (new_manifest, new_folder) = copy(&format!("{name}-new"), new.0, new.1)?;
    let current = AddonCopy {
        manifest: &current_manifest,
        folder: &current_folder,
    };
    let new = AddonCopy {
        manifest: &new_manifest,
        folder: &new_folder,
    };
    Ok(check_copy(&image, &current, &new, "device"))
}

#[test]
fn a_good_copy_passes_and_its_test_runs_without_the_account() -> Result<()> {
    let visitor = r#"fn one() { if username() == "" { "https://example.org/a.m3u8" } }"#;
    let pass = verdict("pass", ACCOUNT, (ACCOUNT, GOOD), (ACCOUNT, visitor))?;
    assert_eq!(pass, Verdict::Pass);
    assert_eq!(verdict("plain", "", ("", GOOD), ("", GOOD))?, Verdict::Pass);
    Ok(())
}

#[test]
fn an_account_add_on_keeps_its_account_and_hosts() -> Result<()> {
    let more = "net_allow = [\"a.example\", \"b.example\"]\naccount = \"x\"\n";
    assert_eq!(
        verdict("hosts", ACCOUNT, (ACCOUNT, GOOD), (more, GOOD))?,
        Verdict::Refuse("it adds the host b.example; that needs a new image".to_owned())
    );
    let other = "net_allow = [\"a.example\"]\naccount = \"y\"\n";
    let changes = Verdict::Refuse("it changes its account; that needs a new image".to_owned());
    assert_eq!(
        verdict("other", ACCOUNT, (ACCOUNT, GOOD), (other, GOOD))?,
        changes
    );
    let added = verdict("new", "", ("", GOOD), ("account = \"x\"\n", GOOD))?;
    assert_eq!(added, changes);
    let fewer = verdict(
        "fewer",
        ACCOUNT,
        (ACCOUNT, GOOD),
        ("account = \"x\"\n", GOOD),
    )?;
    assert_eq!(fewer, Verdict::Pass);
    let free = verdict(
        "free",
        "",
        ("", GOOD),
        ("net_allow = [\"c.example\"]\n", GOOD),
    )?;
    assert_eq!(free, Verdict::Pass);
    Ok(())
}

#[test]
fn a_script_that_does_not_compile_or_lacks_a_function_is_refused() -> Result<()> {
    let Verdict::Refuse(reason) = verdict("broken", "", ("", GOOD), ("", "fn one( {"))? else {
        panic!("not refused");
    };
    assert!(reason.starts_with("main.rhai: "), "{reason}");
    assert_eq!(
        verdict("lacks", "", ("", GOOD), ("", "fn two() { 1 }"))?,
        Verdict::Refuse("main.rhai: there is no function one()".to_owned())
    );
    Ok(())
}

#[test]
fn a_failed_test_waits_when_the_copy_in_use_fails_it_too() -> Result<()> {
    let reason = "test one: the service does not answer".to_owned();
    assert_eq!(
        verdict("refuse", ACCOUNT, (ACCOUNT, GOOD), (ACCOUNT, DOWN))?,
        Verdict::Refuse(reason.clone())
    );
    assert_eq!(
        verdict("wait", ACCOUNT, (ACCOUNT, DOWN), (ACCOUNT, DOWN))?,
        Verdict::Wait(reason)
    );
    Ok(())
}
