// SPDX-License-Identifier: GPL-3.0-only
//! The index of the shipped add-ons' updates on the release `addons` (Chat Master D-368,
//! D-369): which version of each add-on is there, in which file, with its SHA-256.

use std::path::Path;
use std::time::Duration;

use serde_json::Value;

use crate::error::ResolverError;
use crate::fetch::fetch_text;

/// The index's file name on the release.
pub const ADDON_INDEX: &str = "index.json";

/// One add-on of the index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddonRelease {
    /// The add-on's id, e.g. `rtbf.auvio`.
    pub id: String,
    /// Its version, e.g. `1.1.0`.
    pub version: String,
    /// Its zip's file name on the release, e.g. `rtbf.auvio-1.1.0.zip`.
    pub file: String,
    /// The zip's SHA-256, as lower-case hex.
    pub sha256: String,
}

/// Reads the index at `<base>index.json`; `base` ends with `/`.
///
/// # Errors
///
/// [`ResolverError::Http`] when it cannot be fetched or is not an index.
pub fn fetch_addon_index(
    base: &str,
    timeout: Duration,
) -> Result<Vec<AddonRelease>, ResolverError> {
    let url = format!("{base}{ADDON_INDEX}");
    let text = fetch_text(&url, timeout)?;
    parse_addon_index(&text).map_err(|message| ResolverError::Http { url, message })
}

/// The add-ons that `text` lists, as `{"addons": [{"id", "version", "file", "sha256"}]}`.
/// Every field is checked: an id and a file of `a-z`, `0-9`, `.` and `-` (and `.zip` for the
/// file), a SHA-256 of 64 hex digits.
///
/// # Errors
///
/// Why `text` is not an index.
pub fn parse_addon_index(text: &str) -> Result<Vec<AddonRelease>, String> {
    let value: Value = serde_json::from_str(text).map_err(|error| error.to_string())?;
    let Some(addons) = value.get("addons").and_then(Value::as_array) else {
        return Err("no list of add-ons".to_owned());
    };
    addons.iter().map(release).collect()
}

/// Whether `name` is made of `a-z`, `0-9`, `.` and `-` and does not start with `.`.
fn name_ok(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('.')
        && (name.chars())
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '.' || c == '-')
}

/// One entry of the list, checked.
fn release(entry: &Value) -> Result<AddonRelease, String> {
    let field = |name: &str| {
        (entry.get(name).and_then(Value::as_str))
            .map(str::to_owned)
            .ok_or_else(|| format!("an add-on without {name}"))
    };
    let release = AddonRelease {
        id: field("id")?,
        version: field("version")?,
        file: field("file")?,
        sha256: field("sha256")?.to_ascii_lowercase(),
    };
    if !name_ok(&release.id)
        || !name_ok(&release.file)
        || Path::new(&release.file)
            .extension()
            .is_none_or(|ext| ext != "zip")
    {
        return Err(format!("add-on {}: a bad id or file name", release.id));
    }
    if release.sha256.len() != 64 || !release.sha256.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(format!("add-on {}: a bad SHA-256", release.id));
    }
    Ok(release)
}
