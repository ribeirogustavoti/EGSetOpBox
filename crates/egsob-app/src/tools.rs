// SPDX-License-Identifier: GPL-3.0-only
//! `egsob --update-tools`: updates deno and yt-dlp, run by `egsob-tools-update.service`
//! (Chat Master D-196).

use std::process::ExitCode;

use egsob_core::{log, update_tools};

/// Updates the tools, prints one line per tool (journald) and fails when any update failed.
pub fn run() -> ExitCode {
    let mut failed = false;
    for report in update_tools() {
        match report.result {
            Ok(text) => log::info(&format!("{}: {text}", report.tool)),
            Err(error) => {
                log::error(&format!("{}: {error}", report.tool));
                failed = true;
            }
        }
    }
    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
