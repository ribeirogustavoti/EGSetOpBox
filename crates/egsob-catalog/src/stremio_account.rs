// SPDX-License-Identifier: GPL-3.0-only
//! The Stremio account (Chat Master D-478, D-479, D-483): signing in with an e-mail and a
//! password, signing out, and the account's add-ons, read from Stremio's API.

use std::fmt;
use std::time::Duration;

use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::CatalogError;

/// Stremio's API.
pub const STREMIO_API: &str = "https://api.strem.io/api";

/// How long a request may take.
const TIMEOUT: Duration = Duration::from_secs(10);

/// The most of an answer that is read: 4 MiB, as an add-on's answers (D-333).
const MAX_ANSWER: u64 = 4 * 1024 * 1024;

/// A session key of the account; it is never shown.
#[derive(Clone, PartialEq, Eq)]
pub struct AuthKey(String);

impl AuthKey {
    /// The key `key`, as it was kept.
    #[must_use]
    pub fn new(key: String) -> Self {
        Self(key)
    }

    /// The key itself, to keep it.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for AuthKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthKey(<hidden>)")
    }
}

/// What Stremio answered: what was asked, or its refusal with its message.
#[derive(Debug, PartialEq, Eq)]
pub enum AccountAnswer<T> {
    /// What was asked.
    Done(T),
    /// Stremio refused, e.g. `Wrong passphrase` or `Session does not exist`.
    Refused(String),
}

/// Stremio's answer: its `result`, or its `error`, both with HTTP 200.
#[derive(Deserialize)]
struct RawAnswer<T> {
    result: Option<T>,
    error: Option<RawError>,
}

/// Stremio's refusal.
#[derive(Deserialize)]
struct RawError {
    #[serde(default)]
    message: String,
}

/// The result of a sign-in.
#[derive(Deserialize)]
struct RawLogin {
    #[serde(rename = "authKey")]
    auth_key: String,
}

/// An add-on of the account.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountAddon {
    /// Its manifest's URL.
    pub url: String,
    /// Its name, from its manifest.
    pub name: String,
    /// Whether it is one of Stremio's own (`flags.official`).
    pub official: bool,
}

/// The result of `addonCollectionGet`.
#[derive(Deserialize)]
struct RawCollection {
    addons: Vec<RawAccountAddon>,
}

/// An add-on of the collection.
#[derive(Deserialize)]
struct RawAccountAddon {
    #[serde(rename = "transportUrl")]
    transport_url: String,
    manifest: RawAddonName,
    #[serde(default)]
    flags: RawFlags,
}

/// The part of an add-on's manifest that is kept.
#[derive(Deserialize)]
struct RawAddonName {
    name: String,
}

/// An add-on's flags.
#[derive(Deserialize, Default)]
struct RawFlags {
    #[serde(default)]
    official: bool,
}

/// The Stremio account's API.
pub struct StremioAccount {
    api: String,
    agent: ureq::Agent,
}

impl StremioAccount {
    /// The API at `api` ([`STREMIO_API`], or a test server's).
    #[must_use]
    pub fn new(api: &str) -> Self {
        let agent = ureq::Agent::config_builder()
            .timeout_global(Some(TIMEOUT))
            .build()
            .into();
        Self {
            api: api.trim_end_matches('/').to_owned(),
            agent,
        }
    }

    /// Signs in with `email` and `password`: the session's key, or Stremio's refusal.
    ///
    /// # Errors
    ///
    /// [`CatalogError::Http`] when Stremio cannot be asked, [`CatalogError::Json`] when its
    /// answer is not the one expected; neither holds the e-mail or the password.
    pub fn sign_in(
        &self,
        email: &str,
        password: &str,
    ) -> Result<AccountAnswer<AuthKey>, CatalogError> {
        let body =
            json!({"type": "Login", "email": email, "password": password, "facebook": false});
        let answer: AccountAnswer<RawLogin> = self.post("login", &body)?;
        Ok(match answer {
            AccountAnswer::Done(login) => AccountAnswer::Done(AuthKey(login.auth_key)),
            AccountAnswer::Refused(message) => AccountAnswer::Refused(message),
        })
    }

    /// Signs the session `key` out; a session Stremio no longer knows is out already.
    ///
    /// # Errors
    ///
    /// [`CatalogError::Http`] or [`CatalogError::Json`] as for [`StremioAccount::sign_in`].
    pub fn sign_out(&self, key: &AuthKey) -> Result<(), CatalogError> {
        let body = json!({"type": "Logout", "authKey": key.0});
        let _: AccountAnswer<Value> = self.post("logout", &body)?;
        Ok(())
    }

    /// The add-ons of the account of session `key`, in the account's order, or Stremio's
    /// refusal (e.g. a session it no longer knows).
    ///
    /// # Errors
    ///
    /// [`CatalogError::Http`] or [`CatalogError::Json`] as for [`StremioAccount::sign_in`].
    pub fn addons(&self, key: &AuthKey) -> Result<AccountAnswer<Vec<AccountAddon>>, CatalogError> {
        let body = json!({"type": "AddonCollectionGet", "authKey": key.0, "update": true});
        let answer: AccountAnswer<RawCollection> = self.post("addonCollectionGet", &body)?;
        Ok(match answer {
            AccountAnswer::Done(collection) => AccountAnswer::Done(
                (collection.addons.into_iter())
                    .map(|addon| AccountAddon {
                        url: addon.transport_url,
                        name: addon.manifest.name,
                        official: addon.flags.official,
                    })
                    .collect(),
            ),
            AccountAnswer::Refused(message) => AccountAnswer::Refused(message),
        })
    }

    /// Posts `body` to `method` and reads Stremio's answer, up to 4 MiB.
    fn post<T: DeserializeOwned>(
        &self,
        method: &str,
        body: &Value,
    ) -> Result<AccountAnswer<T>, CatalogError> {
        let http = |error: ureq::Error| CatalogError::Http {
            what: format!("stremio {method}"),
            message: error.to_string(),
        };
        let mut response = (self.agent.post(format!("{}/{method}", self.api)))
            .header("Content-Type", "application/json")
            .send(body.to_string())
            .map_err(http)?;
        let text = (response.body_mut().with_config())
            .limit(MAX_ANSWER)
            .read_to_string()
            .map_err(http)?;
        let json = |message: String| CatalogError::Json {
            what: format!("stremio {method}"),
            message,
        };
        let raw: RawAnswer<T> = serde_json::from_str(&text).map_err(|e| json(e.to_string()))?;
        match (raw.result, raw.error) {
            (_, Some(error)) => Ok(AccountAnswer::Refused(error.message)),
            (Some(result), None) => Ok(AccountAnswer::Done(result)),
            (None, None) => Err(json("neither a result nor an error".to_owned())),
        }
    }
}
