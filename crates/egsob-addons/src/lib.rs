// SPDX-License-Identifier: GPL-3.0-only
//! Add-ons: manifests, package manager, Rhai and repo client.

use std::error::Error;
use std::fmt;

mod manifest;

pub use manifest::{API, AddonInfo, Channel, ChannelSource, Manifest, Script, parse_manifest};

/// Why an add-on cannot be used.
#[derive(Debug)]
pub enum AddonError {
    /// `manifest.toml` is not valid TOML or does not have the manifest's layout.
    Toml(toml::de::Error),
    /// The manifest breaks a rule of Chat Master D-285, described by the text.
    Invalid(String),
}

impl fmt::Display for AddonError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Toml(source) => write!(f, "manifest.toml: {}", source.message()),
            Self::Invalid(reason) => write!(f, "{reason}"),
        }
    }
}

impl Error for AddonError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Toml(source) => Some(source),
            Self::Invalid(_) => None,
        }
    }
}
