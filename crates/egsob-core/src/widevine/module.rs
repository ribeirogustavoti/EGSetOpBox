// SPDX-License-Identifier: GPL-3.0-only
//! Google's module on the box: downloaded from Google once its licence is accepted (Chat
//! Master D-350, D-351, D-356). Next to the module are the licence text that was accepted
//! and the SHA-256 of its package.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use egsob_resolver::{
    WidevinePackage, download_verified, extract_file, fetch_entry, latest_widevine,
    run_with_timeout, swap_in, write_hash_file,
};

use crate::error::CoreError;
use crate::task::Task;

/// Limit for a small request to Google.
const ASK_TIME: Duration = Duration::from_secs(20);

/// Limit for the download of the package, about 20 MB.
const DOWNLOAD_TIME: Duration = Duration::from_mins(5);

/// Limit for a new module to start and stop.
const START_TIME: Duration = Duration::from_secs(30);

/// Whether a Widevine stream needs an answer to Google's licence first: the box has no
/// module, or Google changed the text since it was accepted.
#[must_use]
pub fn widevine_needs_licence() -> bool {
    ModuleFiles::on_box().needs_licence()
}

/// Asks Google for its licence text now. This does not download the module.
#[must_use]
pub fn fetch_widevine_licence() -> Task<String> {
    Task::start(|| licence_of(&latest()?))
}

/// Downloads and installs the module, whose licence text `accepted` was accepted.
#[must_use]
pub fn install_widevine(accepted: String) -> Task<()> {
    Task::start(move || ModuleFiles::on_box().install(&accepted))
}

/// The module's file; the others are next to it.
#[derive(Debug)]
pub(super) struct ModuleFiles {
    module: PathBuf,
}

impl ModuleFiles {
    pub(super) fn on_box() -> Self {
        Self {
            module: super::module_path().to_owned(),
        }
    }

    /// The licence text that was accepted.
    fn licence(&self) -> PathBuf {
        self.module.with_file_name("LICENSE")
    }

    /// A licence text of Google's that was not accepted yet.
    fn new_licence(&self) -> PathBuf {
        self.module.with_file_name("LICENSE.new")
    }

    /// The SHA-256 of the installed package.
    fn hash(&self) -> PathBuf {
        self.module.with_file_name("package.sha256")
    }

    fn needs_licence(&self) -> bool {
        !self.module.exists() || self.new_licence().exists()
    }

    fn install(&self, accepted: &str) -> Result<(), CoreError> {
        let package = latest()?;
        if licence_of(&package)? != accepted {
            return Err(CoreError::message("Google changed its licence; try again"));
        }
        let new = self.download(&package)?;
        self.put(&new, &package.sha256, accepted)
    }

    /// Downloads `package` and returns its module, which has shown that it starts.
    fn download(&self, package: &WidevinePackage) -> Result<PathBuf, CoreError> {
        let new = self.module.with_extension("so.new");
        let file = self.module.with_file_name("package.crx3");
        if let Some(dir) = self.module.parent() {
            fs::create_dir_all(dir).map_err(CoreError::service)?;
        }
        download_verified(&package.url, &file, &package.sha256, DOWNLOAD_TIME)
            .and_then(|()| extract_file(&file, &WidevinePackage::module(), &new))
            .map_err(CoreError::service)?;
        fs::remove_file(&file).map_err(CoreError::service)?;
        if let Err(error) = starts(&new) {
            fs::remove_file(&new).ok();
            return Err(error);
        }
        Ok(new)
    }

    /// Puts the module `new` in place, from the package with this `sha256`; the one before
    /// is kept as `.previous`.
    fn put(&self, new: &Path, sha256: &str, accepted: &str) -> Result<(), CoreError> {
        fs::write(self.licence(), accepted).map_err(CoreError::service)?;
        swap_in(new, &self.module).map_err(CoreError::service)?;
        write_hash_file(&self.hash(), sha256).map_err(CoreError::service)?;
        if self.new_licence().exists() {
            fs::remove_file(self.new_licence()).map_err(CoreError::service)?;
        }
        Ok(())
    }
}

fn latest() -> Result<WidevinePackage, CoreError> {
    latest_widevine(ASK_TIME).map_err(CoreError::service)
}

fn licence_of(package: &WidevinePackage) -> Result<String, CoreError> {
    fetch_entry(
        &package.url,
        package.size,
        WidevinePackage::LICENCE,
        ASK_TIME,
    )
    .map_err(CoreError::service)
}

/// Starts a helper with the module at `module`; without commands it ends by itself.
fn starts(module: &Path) -> Result<(), CoreError> {
    let program = std::env::current_exe().map_err(CoreError::service)?;
    let arguments = ["--widevine", &module.to_string_lossy()];
    run_with_timeout(&program, &arguments, START_TIME).map_err(CoreError::service)?;
    Ok(())
}

#[cfg(test)]
mod tests;
