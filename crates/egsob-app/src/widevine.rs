// SPDX-License-Identifier: GPL-3.0-only
//! `egsob --widevine <module>`: the helper process that holds Google's Widevine module
//! (Chat Master D-354), started by the TV interface.

use std::path::Path;
use std::process::ExitCode;

use egsob_core::{log, run_widevine};

/// Runs the helper with the module named on the command line, until the TV interface ends.
pub fn run() -> ExitCode {
    let Some(module) = std::env::args_os().nth(2) else {
        log::error("--widevine needs the path of the module");
        return ExitCode::FAILURE;
    };
    match run_widevine(Path::new(&module)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            log::error(&error.to_string());
            ExitCode::FAILURE
        }
    }
}
