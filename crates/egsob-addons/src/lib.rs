// SPDX-License-Identifier: GPL-3.0-only
//! Add-ons: manifests, package manager, Rhai and repo client.

use std::error::Error;
use std::fmt;
use std::io;
use std::path::PathBuf;

mod load;
mod manifest;
mod script;
mod titles;
mod update_check;

pub use load::{Loaded, MANIFEST, load_dir};
pub use manifest::{
    API, AddonInfo, Catalog, Channel, ChannelSource, Manifest, Script, is_newer, parse_manifest,
};
pub use script::{
    Account, Context, Resolved, ScriptCall, ScriptStream, StreamHeaders, check_script, run_resolve,
    run_script,
};
pub use titles::{
    ScriptMeta, ScriptStreamItem, ScriptTitle, ScriptVideo, run_catalog, run_meta, run_streams,
    run_streams_keeping,
};
pub use update_check::{AddonCopy, Verdict, check_copy};

/// Why an add-on cannot be used.
#[derive(Debug)]
pub enum AddonError {
    /// `manifest.toml` is not valid TOML or does not have the manifest's layout.
    Toml(toml::de::Error),
    /// The manifest breaks a rule of Chat Master D-285, described by the text.
    Invalid(String),
    /// The add-on's script failed: it does not compile, broke a limit, raised an error or
    /// returned something that is not a stream.
    Script(String),
    /// The script says why there is no stream, in words for the viewer (API 2).
    Told {
        /// The words.
        reason: String,
        /// Whether the service refused the account's user name or password.
        refused: bool,
    },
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
            Self::Invalid(reason) | Self::Script(reason) | Self::Told { reason, .. } => {
                write!(f, "{reason}")
            }
            Self::Io { path, source } => write!(f, "cannot read {}: {source}", path.display()),
        }
    }
}

impl Error for AddonError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Toml(source) => Some(source),
            Self::Io { source, .. } => Some(source),
            Self::Invalid(_) | Self::Script(_) | Self::Told { .. } => None,
        }
    }
}
