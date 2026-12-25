// SPDX-License-Identifier: GPL-3.0-only
//! DRM detection in HLS and DASH manifests before they are played (Chat Master D-309). DRM
//! is detected, never circumvented (D-20).

use std::time::Duration;

use crate::error::ResolverError;

/// The most of a manifest that is read: 2 MiB.
const MAX_MANIFEST: u64 = 2 * 1024 * 1024;

/// The DASH scheme that marks common encryption without naming a DRM system.
const MP4_PROTECTION: &str = "urn:mpeg:dash:mp4protection:2011";

/// HLS key formats that name a DRM system (D-309).
const DRM_KEY_FORMATS: [&str; 5] = [
    "com.widevine.alpha",
    "urn:uuid:edef8ba9-79d6-4ace-a3c8-27dcd51d21ed",
    "com.microsoft.playready",
    "urn:uuid:9a04f079-9840-4286-ab92-e65be0885f95",
    "com.apple.streamingkeydelivery",
];

/// The kind of a streaming manifest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Manifest {
    /// An HLS playlist (`.m3u8`).
    Hls,
    /// A DASH manifest (`.mpd`).
    Dash,
}

impl Manifest {
    /// The manifest kind of an `http` or `https` URL whose path ends in `.m3u8` or `.mpd`;
    /// `None` for any other URL.
    #[must_use]
    pub fn of(url: &str) -> Option<Self> {
        let lower = url.to_ascii_lowercase();
        if !lower.starts_with("http://") && !lower.starts_with("https://") {
            return None;
        }
        let path = lower.split(['?', '#']).next().unwrap_or_default();
        match path.rsplit_once('.').map(|(_, extension)| extension) {
            Some("m3u8") => Some(Self::Hls),
            Some("mpd") => Some(Self::Dash),
            _ => None,
        }
    }
}

/// Whether the HLS playlist `text` asks for a DRM system: an `#EXT-X-KEY` or
/// `#EXT-X-SESSION-KEY` with a `SAMPLE-AES` method or the key format of a DRM system.
/// `AES-128` alone is not DRM.
#[must_use]
pub fn hls_has_drm(text: &str) -> bool {
    text.lines()
        .filter_map(|line| {
            let line = line.trim();
            line.strip_prefix("#EXT-X-KEY:")
                .or_else(|| line.strip_prefix("#EXT-X-SESSION-KEY:"))
        })
        .any(|attributes| {
            let method = attribute(attributes, "METHOD").unwrap_or_default();
            let format = attribute(attributes, "KEYFORMAT").unwrap_or_default();
            method.to_ascii_uppercase().starts_with("SAMPLE-AES")
                || DRM_KEY_FORMATS.contains(&format.to_ascii_lowercase().as_str())
        })
}

/// The URL of the first variant of the HLS master playlist `text` at `base`, made absolute;
/// `None` when it is not a master playlist.
#[must_use]
pub fn hls_first_variant(text: &str, base: &str) -> Option<String> {
    let mut lines = text.lines().map(str::trim);
    lines.find(|line| line.starts_with("#EXT-X-STREAM-INF"))?;
    let uri = lines.find(|line| !line.is_empty() && !line.starts_with('#'))?;
    Some(join(base, uri))
}

/// Whether the DASH manifest `text` names a DRM system: a `ContentProtection` whose scheme is
/// not the plain MP4 protection scheme.
#[must_use]
pub fn dash_has_drm(text: &str) -> bool {
    text.split("<ContentProtection").skip(1).any(|element| {
        let tag = element.split('>').next().unwrap_or_default();
        let scheme = tag
            .split("schemeIdUri=\"")
            .nth(1)
            .and_then(|rest| rest.split('"').next())
            .unwrap_or_default();
        !scheme.eq_ignore_ascii_case(MP4_PROTECTION)
    })
}

/// Fetches the manifest at `url` (and, for an HLS master playlist, its first variant) and
/// tells whether it asks for DRM; each request gives up after `timeout` and reads at most
/// 2 MiB.
///
/// # Errors
///
/// [`ResolverError::Http`] when a request fails or a manifest is too large.
pub fn has_drm(url: &str, manifest: Manifest, timeout: Duration) -> Result<bool, ResolverError> {
    let text = fetch(url, timeout)?;
    match manifest {
        Manifest::Dash => Ok(dash_has_drm(&text)),
        Manifest::Hls if hls_has_drm(&text) => Ok(true),
        Manifest::Hls => match hls_first_variant(&text, url) {
            Some(variant) => Ok(hls_has_drm(&fetch(&variant, timeout)?)),
            None => Ok(false),
        },
    }
}

/// The value of `name` in an HLS attribute list, without quotes.
fn attribute<'t>(attributes: &'t str, name: &str) -> Option<&'t str> {
    let start = attributes
        .match_indices(name)
        .map(|(at, _)| at)
        .find(|at| *at == 0 || attributes[..*at].ends_with(','))?;
    let value = attributes[start + name.len()..].strip_prefix('=')?;
    match value.strip_prefix('"') {
        Some(quoted) => quoted.split('"').next(),
        None => value.split(',').next(),
    }
}

/// `uri` made absolute against the playlist URL `base`.
fn join(base: &str, uri: &str) -> String {
    if uri.contains("://") {
        return uri.to_owned();
    }
    let base = base.split(['?', '#']).next().unwrap_or_default();
    if let Some(path) = uri.strip_prefix('/') {
        let origin_end = base
            .find("://")
            .and_then(|at| base[at + 3..].find('/').map(|slash| at + 3 + slash))
            .unwrap_or(base.len());
        return format!("{}/{path}", &base[..origin_end]);
    }
    match base.rfind('/') {
        Some(slash) => without_dots(&format!("{}/{uri}", &base[..slash])),
        None => uri.to_owned(),
    }
}

/// `url` with its path's `.` and `..` segments resolved (RFC 3986 §5.2.4), as a player does:
/// a server may answer 404 to a path that still has them.
fn without_dots(url: &str) -> String {
    let (head, query) = url.split_at(url.find(['?', '#']).unwrap_or(url.len()));
    let path_start = (head.find("://").map(|at| at + 3))
        .and_then(|host| head[host..].find('/').map(|slash| host + slash))
        .unwrap_or(head.len());
    let mut segments: Vec<&str> = Vec::new();
    for segment in head[path_start..].split('/').skip(1) {
        match segment {
            "." => {}
            ".." => {
                segments.pop();
            }
            _ => segments.push(segment),
        }
    }
    format!("{}/{}{query}", &head[..path_start], segments.join("/"))
}

/// The text at `url`, at most [`MAX_MANIFEST`] bytes.
fn fetch(url: &str, timeout: Duration) -> Result<String, ResolverError> {
    let http = |error: ureq::Error| ResolverError::Http {
        url: url.to_owned(),
        message: error.to_string(),
    };
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(timeout))
        .build()
        .into();
    let mut response = agent.get(url).call().map_err(http)?;
    response
        .body_mut()
        .with_config()
        .limit(MAX_MANIFEST)
        .read_to_string()
        .map_err(http)
}
