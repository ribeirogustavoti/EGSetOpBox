// SPDX-License-Identifier: GPL-3.0-only
//! Stremio's community add-ons (Chat Master D-480): the list read from Cinemeta's fixed
//! address, without the add-ons that must be configured on a website first.

use std::time::Duration;

use serde::Deserialize;

use crate::CatalogError;

/// The community list's fixed address (D-480).
pub const COMMUNITY_ADDONS: &str = "https://v3-cinemeta.strem.io/addon_catalog/all/community.json";

/// How long reading the list may take.
const TIMEOUT: Duration = Duration::from_secs(10);

/// The most of the list that is read: 4 MiB (it was 173 KiB on 2026-12-26).
const MAX_LIST: u64 = 4 * 1024 * 1024;

/// An add-on of the community list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommunityAddon {
    /// Its manifest's URL.
    pub url: String,
    /// Its name.
    pub name: String,
    /// Its description; empty when it has none.
    pub description: String,
    /// The types it knows: `movie`, `series`…
    pub types: Vec<String>,
}

/// The community list: the add-ons that can be installed as they are, in the list's order,
/// and how many were left out because they must be configured first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommunityList {
    /// The add-ons that need no configuration.
    pub addons: Vec<CommunityAddon>,
    /// How many add-ons need a configuration.
    pub configurable: usize,
}

/// The list's JSON.
#[derive(Deserialize)]
struct RawList {
    addons: Vec<RawEntry>,
}

/// An add-on of the list.
#[derive(Deserialize)]
struct RawEntry {
    #[serde(rename = "transportUrl")]
    transport_url: String,
    manifest: RawManifest,
}

/// The part of an add-on's manifest that is kept.
#[derive(Deserialize)]
struct RawManifest {
    name: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    types: Vec<String>,
    #[serde(default, rename = "behaviorHints")]
    hints: RawHints,
}

/// An add-on's hints.
#[derive(Deserialize, Default)]
struct RawHints {
    #[serde(default, rename = "configurationRequired")]
    configuration_required: bool,
}

/// Reads the community list at `address` ([`COMMUNITY_ADDONS`], or a test server's).
///
/// # Errors
///
/// [`CatalogError::Http`] when it cannot be read, [`CatalogError::Json`] when it is not the
/// list expected.
pub fn community_addons(address: &str) -> Result<CommunityList, CatalogError> {
    let what = || "stremio community add-ons".to_owned();
    let http = |error: ureq::Error| CatalogError::Http {
        what: what(),
        message: error.to_string(),
    };
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(TIMEOUT))
        .build()
        .into();
    let mut response = agent.get(address).call().map_err(http)?;
    let text = (response.body_mut().with_config())
        .limit(MAX_LIST)
        .read_to_string()
        .map_err(http)?;
    let raw: RawList = serde_json::from_str(&text).map_err(|error| CatalogError::Json {
        what: what(),
        message: error.to_string(),
    })?;
    Ok(list(raw))
}

/// The add-ons of `raw` that need no configuration, and how many do.
fn list(raw: RawList) -> CommunityList {
    let (configurable, ready): (Vec<_>, Vec<_>) =
        (raw.addons.into_iter()).partition(|entry| entry.manifest.hints.configuration_required);
    CommunityList {
        addons: (ready.into_iter())
            .map(|entry| CommunityAddon {
                url: entry.transport_url,
                name: entry.manifest.name,
                description: entry.manifest.description,
                types: entry.manifest.types,
            })
            .collect(),
        configurable: configurable.len(),
    }
}
