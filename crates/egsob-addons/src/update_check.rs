// SPDX-License-Identifier: GPL-3.0-only
//! The checks that a new copy of an add-on passes before it is used (Chat Master D-370): its
//! manifest keeps the image's id and account, adds no host to an add-on with an account, its
//! script compiles with its functions, and its test gives a stream without the account.

use std::path::Path;

use crate::manifest::{ChannelSource, Manifest};
use crate::script::{Context, ScriptCall, check_script, run_script};

/// One copy of an add-on: its checked manifest and the folder it was read from.
#[derive(Debug, Clone, Copy)]
pub struct AddonCopy<'a> {
    /// Its manifest.
    pub manifest: &'a Manifest,
    /// Its folder.
    pub folder: &'a Path,
}

/// What the checks say of a new copy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// It may be used.
    Pass,
    /// Its test failed, but so does the copy in use: the service is likely down, so the next
    /// update tries again.
    Wait(String),
    /// It must not be used, for this reason.
    Refuse(String),
}

/// Checks `new` against the image's manifest `image` and the copy in use `current`; a test
/// runs with the box's id `device` and no account.
#[must_use]
pub fn check_copy(
    image: &Manifest,
    current: &AddonCopy<'_>,
    new: &AddonCopy<'_>,
    device: &str,
) -> Verdict {
    if let Err(reason) = keeps_rules(image, new.manifest) {
        return Verdict::Refuse(reason);
    }
    if let Err(reason) = compiles(new) {
        return Verdict::Refuse(reason);
    }
    let Some(test) = test_of(new) else {
        return Verdict::Pass;
    };
    let Err(reason) = run(new, test, device) else {
        return Verdict::Pass;
    };
    match test_of(current).map(|test| run(current, test, device)) {
        Some(Err(_)) => Verdict::Wait(reason),
        _ => Verdict::Refuse(reason),
    }
}

/// The new manifest keeps the image's id and account; with an account, it reaches no host
/// that the image's does not.
fn keeps_rules(image: &Manifest, new: &Manifest) -> Result<(), String> {
    if new.addon.id != image.addon.id {
        return Err(format!("its id is {}", new.addon.id));
    }
    let account = |manifest: &Manifest| (manifest.script.as_ref()).and_then(|s| s.account.clone());
    if account(new) != account(image) {
        return Err("it changes its account; that needs a new image".to_owned());
    }
    let hosts = |manifest: &Manifest| (manifest.script.as_ref()).map(|s| s.net_allow.clone());
    let allowed = hosts(image).unwrap_or_default();
    let added = (hosts(new).unwrap_or_default().into_iter()).find(|host| !allowed.contains(host));
    match (account(image), added) {
        (Some(_), Some(host)) => Err(format!("it adds the host {host}; that needs a new image")),
        _ => Ok(()),
    }
}

/// The script, when there is one, compiles and has every function its channels and its test
/// name.
fn compiles(copy: &AddonCopy<'_>) -> Result<(), String> {
    let Some(script) = &copy.manifest.script else {
        return Ok(());
    };
    let mut functions: Vec<&str> = (copy.manifest.channels.iter())
        .filter_map(|channel| match &channel.source {
            ChannelSource::Resolve(function) => Some(function.as_str()),
            _ => None,
        })
        .collect();
    functions.extend(script.test.as_deref());
    check_script(&call(copy, ""), &functions).map_err(|error| error.to_string())
}

/// The test function of a copy, when its manifest names one.
fn test_of<'a>(copy: &AddonCopy<'a>) -> Option<&'a str> {
    (copy.manifest.script.as_ref()).and_then(|script| script.test.as_deref())
}

/// Runs `function` of the copy's script without the account; it must give a stream.
fn run(copy: &AddonCopy<'_>, function: &str, device: &str) -> Result<(), String> {
    let context = Context {
        device: device.to_owned(),
        ..Context::default()
    };
    (run_script(&call(copy, function), &context).stream)
        .map(drop)
        .map_err(|error| format!("test {function}: {error}"))
}

/// A run of `function` of the copy's script.
fn call(copy: &AddonCopy<'_>, function: &str) -> ScriptCall {
    let script = copy.manifest.script.as_ref();
    ScriptCall {
        id: copy.manifest.addon.id.clone(),
        folder: copy.folder.to_owned(),
        entry: script.map_or_else(String::new, |script| script.entry.clone()),
        net_allow: script.map_or_else(Vec::new, |script| script.net_allow.clone()),
        function: function.to_owned(),
    }
}
