// SPDX-License-Identifier: GPL-3.0-only
//! Finding Google's Widevine module where Google publishes it: the update service of Chrome's
//! components (Chat Master D-351, D-356).

use std::env;
use std::time::Duration;

use serde_json::{Value, json};

use crate::error::ResolverError;
use crate::fetch::{agent, http_error};

/// Google's update service.
const SERVICE: &str = "https://update.googleapis.com/service/update2/json";

/// The module's id there.
const MODULE: &str = "oimompecagnajdejgnnjijobebaeigek";

/// The asking program's version. The service offers nothing to an old one, and this one does
/// not get old.
const ASKER: &str = "999.0.0.0";

/// The package that Google offers now: a zip archive behind a signature.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WidevinePackage {
    /// The module's version, e.g. `4.10.3112.0`.
    pub version: String,
    /// Where to download it, over HTTPS.
    pub url: String,
    /// Its size in bytes.
    pub size: u64,
    /// Its SHA-256, as lower-case hex.
    pub sha256: String,
}

impl WidevinePackage {
    /// The licence text in the package.
    pub const LICENCE: &str = "LICENSE";

    /// The module in the package, for this kind of machine.
    #[must_use]
    pub fn module() -> String {
        format!("_platform_specific/linux_{}/libwidevinecdm.so", machine())
    }
}

/// This machine's name at the service: `arm64` on the Pi, `x64` in the VM.
fn machine() -> &'static str {
    match env::consts::ARCH {
        "aarch64" => "arm64",
        _ => "x64",
    }
}

/// Asks Google for the newest package for this machine.
///
/// # Errors
///
/// [`ResolverError::Http`] when the request fails or the answer offers no package.
pub fn latest_widevine(timeout: Duration) -> Result<WidevinePackage, ResolverError> {
    let question = json!({"request": {
        "protocol": "3.1",
        "acceptformat": "crx3",
        "updaterversion": ASKER,
        "@os": "linux",
        "arch": machine(),
        "os": {"platform": "Linux", "arch": machine()},
        "app": [{"appid": MODULE, "version": "0.0.0.0", "updatecheck": {}}],
    }});
    let mut response = (agent(timeout).post(SERVICE))
        .header("Content-Type", "application/json")
        .send(question.to_string())
        .map_err(|error| http_error(SERVICE, &error))?;
    let answer = (response.body_mut().read_to_string()).map_err(|e| http_error(SERVICE, &e))?;
    parse_widevine_answer(&answer)
        .ok_or_else(|| http_error(SERVICE, &"it offers no Widevine module"))
}

/// The package in the service's `answer`; `None` when there is none, or when it has no HTTPS
/// address or no SHA-256.
#[must_use]
pub fn parse_widevine_answer(answer: &str) -> Option<WidevinePackage> {
    // The service puts these characters before the JSON.
    let json = answer.trim_start().trim_start_matches(")]}'");
    let answer: Value = serde_json::from_str(json).ok()?;
    let check = answer.pointer("/response/app/0/updatecheck")?;
    let package = check.pointer("/manifest/packages/package/0")?;
    let sha256 = package["hash_sha256"].as_str()?;
    if sha256.len() != 64 || !sha256.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let folder = (check.pointer("/urls/url")?.as_array()?.iter())
        .filter_map(|url| url["codebase"].as_str())
        .find(|url| url.starts_with("https://"))?;
    Some(WidevinePackage {
        version: check.pointer("/manifest/version")?.as_str()?.to_owned(),
        url: format!("{folder}{}", package["name"].as_str()?),
        size: package["size"].as_u64()?,
        sha256: sha256.to_ascii_lowercase(),
    })
}
