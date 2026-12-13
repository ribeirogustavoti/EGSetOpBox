// SPDX-License-Identifier: GPL-3.0-only
//! Add-ons: manifests, package manager, Rhai and repo client.

use std::error::Error;
use std::fmt;
use std::io;
use std::path::PathBuf;

mod load;
mod manifest;

pub use load::{Loaded, MANIFEST, load_dir};
pub use manifest::{API, AddonInfo, Channel, ChannelSource, Manifest, Script, parse_manifest};

/// Why an add-on cannot be used.
#[derive(Debug)]
pub enum AddonError {
    /// `manifest.toml` is not valid TOML or does not have the manifest's layout.
    Toml(toml::de::Error),
    /// The manifest breaks a rule of Chat Master D-285, described by the text.
    Invalid(String),
    /// A file or folder could not be read.
    Io {
        /// The file or folder.
        path: PathBuf,
        /// The underlying error.
        source: io::Error,
    },
}

impl fmt::Display for AddonError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Toml(source) => write!(f, "manifest.toml: {}", source.message()),
            Self::Invalid(reason) => write!(f, "{reason}"),
            Self::Io { path, source } => write!(f, "cannot read {}: {source}", path.display()),
        }
    }
}

impl Error for AddonError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Toml(source) => Some(source),
            Self::Io { source, .. } => Some(source),
            Self::Invalid(_) => None,
        }
    }
}
