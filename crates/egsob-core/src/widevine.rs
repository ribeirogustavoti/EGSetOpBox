// SPDX-License-Identifier: GPL-3.0-only
//! Widevine streams (Chat Master D-350, D-354): a helper process holds Google's module.

use std::io;
use std::path::Path;

use egsob_widevine::helper;

use crate::error::CoreError;

/// Runs this process as the helper, with the module at `path`, until its standard input
/// ends: commands come there and answers go to the standard output.
///
/// # Errors
///
/// When the module does not start, or the standard output is closed.
pub fn run_widevine(path: &Path) -> Result<(), CoreError> {
    helper::run(path, io::stdin().lock(), io::stdout().lock()).map_err(CoreError::service)
}
