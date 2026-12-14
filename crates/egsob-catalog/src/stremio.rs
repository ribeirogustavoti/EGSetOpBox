// SPDX-License-Identifier: GPL-3.0-only
//! The Stremio add-on protocol (Chat Master D-332, D-333): an add-on's manifest, read over
//! HTTP.

use std::time::Duration;

use serde::de::DeserializeOwned;

use crate::CatalogError;
use crate::stremio_json::RawManifest;

/// How long a request may take (D-333).
const TIMEOUT: Duration = Duration::from_secs(10);

/// The most of a manifest that is read: 1 MiB (D-332).
const MAX_MANIFEST: u64 = 1024 * 1024;

/// The end of a manifest's URL; the add-on's base is what comes before it.
const MANIFEST: &str = "/manifest.json";

/// What an add-on says it offers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StremioManifest {
    /// The add-on's id.
    pub id: String,
    /// The add-on's name.
    pub name: String,
    /// The resources it answers: `catalog`, `meta`, `stream`…
    pub resources: Vec<StremioResource>,
    /// The types it knows: `movie`, `series`…
    pub types: Vec<String>,
    /// The ids it knows, by prefix, e.g. `tt`; `None` for any.
    pub id_prefixes: Option<Vec<String>>,
    /// Its catalogs.
    pub catalogs: Vec<StremioCatalog>,
}

/// A resource of an add-on, with its own types and id prefixes when it has them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StremioResource {
    /// The resource, e.g. `stream`.
    pub name: String,
    /// Its types, when they differ from the manifest's.
    pub types: Option<Vec<String>>,
    /// Its id prefixes, when they differ from the manifest's.
    pub id_prefixes: Option<Vec<String>>,
}

/// A catalog of an add-on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StremioCatalog {
    /// Its type, e.g. `movie`.
    pub kind: String,
    /// Its id.
    pub id: String,
    /// Its name (its id when it has none).
    pub name: String,
    /// Whether it can be searched.
    pub search: bool,
    /// Whether it needs an extra (a search text, a genre…) to answer.
    pub required: bool,
}

impl StremioManifest {
    /// Whether the add-on answers `resource` for titles of `kind` with `id`.
    #[must_use]
    pub fn answers(&self, resource: &str, kind: &str, id: &str) -> bool {
        self.resources
            .iter()
            .filter(|found| found.name == resource)
            .any(|found| {
                let types = found.types.as_ref().unwrap_or(&self.types);
                let prefixes = found.id_prefixes.as_ref().or(self.id_prefixes.as_ref());
                types.iter().any(|known| known == kind)
                    && prefixes.is_none_or(|list| list.iter().any(|p| id.starts_with(p.as_str())))
            })
    }
}

/// A Stremio add-on at its base URL.
pub struct Stremio {
    base: String,
    agent: ureq::Agent,
}

impl Stremio {
    /// The add-on whose manifest is at `url`, which ends in `/manifest.json`; `None` for
    /// another URL.
    #[must_use]
    pub fn new(url: &str) -> Option<Self> {
        let base = url.strip_suffix(MANIFEST)?;
        let web = base.starts_with("https://") || base.starts_with("http://");
        let agent = ureq::Agent::config_builder()
            .timeout_global(Some(TIMEOUT))
            .build()
            .into();
        web.then(|| Self {
            base: base.to_owned(),
            agent,
        })
    }

    /// The add-on's manifest.
    ///
    /// # Errors
    ///
    /// [`CatalogError::Http`] when it cannot be read, [`CatalogError::Json`] when it is not
    /// a Stremio manifest.
    pub fn manifest(&self) -> Result<StremioManifest, CatalogError> {
        let raw: RawManifest = self.get("manifest.json", MAX_MANIFEST)?;
        Ok(raw.into_manifest())
    }

    /// The JSON answer of `path` under the base, read up to `limit` bytes.
    fn get<T: DeserializeOwned>(&self, path: &str, limit: u64) -> Result<T, CatalogError> {
        let http = |error: ureq::Error| CatalogError::Http {
            what: path.to_owned(),
            message: error.to_string(),
        };
        let mut response = self
            .agent
            .get(format!("{}/{path}", self.base))
            .call()
            .map_err(http)?;
        let text = (response.body_mut().with_config())
            .limit(limit)
            .read_to_string()
            .map_err(http)?;
        serde_json::from_str(&text).map_err(|error| CatalogError::Json {
            what: path.to_owned(),
            message: error.to_string(),
        })
    }
}
