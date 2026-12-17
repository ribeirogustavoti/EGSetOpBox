// SPDX-License-Identifier: GPL-3.0-only
//! Tool update service: deno, yt-dlp, then Google's Widevine module once it is installed, in
//! `/var/lib/egsob` (Chat Master D-195…D-197, D-356), then the shipped add-ons (D-369).

use std::iter;
use std::time::Duration;

use egsob_resolver::{Outcome, Tool, ToolPaths, UpdateSettings, update};

use crate::addon_update::update_on_box;
use crate::error::CoreError;
use crate::widevine::module::ModuleFiles;

/// Where the box keeps its state and its tools.
pub const STATE_DIR: &str = "/var/lib/egsob";

/// Limit for one HTTP download: 300 s (D-196).
const DOWNLOAD_TIMEOUT: Duration = Duration::from_mins(5);

/// Limit for one tool run (D-198).
const RUN_TIMEOUT: Duration = Duration::from_secs(30);

/// Channel whose live stream yt-dlp's self-test resolves (D-167).
const TEST_HANDLE: &str = "@euronewspt";

/// What the update did for one tool.
#[derive(Debug)]
pub struct ToolReport {
    /// The tool's name, e.g. `yt-dlp`.
    pub tool: &'static str,
    /// What happened, for the log; an error when the run must count as failed.
    pub result: Result<String, CoreError>,
}

/// Updates deno, then yt-dlp (whose self-test uses deno), then the Widevine module, then the
/// add-ons, and reports on each; without a Widevine module there is no report on it.
#[must_use]
pub fn update_tools() -> Vec<ToolReport> {
    let paths = ToolPaths::new(STATE_DIR);
    let settings = UpdateSettings {
        download_timeout: DOWNLOAD_TIMEOUT,
        run_timeout: RUN_TIMEOUT,
        test_handle: TEST_HANDLE,
    };
    let widevine = || {
        let result = ModuleFiles::on_box().update().transpose()?;
        Some(ToolReport {
            tool: "widevine",
            result,
        })
    };
    [Tool::Deno, Tool::YtDlp]
        .into_iter()
        .map(|tool| ToolReport {
            tool: tool.name(),
            result: update(tool, &paths, &settings)
                .map_err(CoreError::service)
                .and_then(describe),
        })
        .chain(iter::once_with(widevine).flatten())
        .chain(iter::once_with(|| ToolReport {
            tool: "add-ons",
            result: update_on_box(),
        }))
        .collect()
}

/// Text for a successful outcome; a kept copy counts as a failed run (D-196).
fn describe(outcome: Outcome) -> Result<String, CoreError> {
    match outcome {
        Outcome::UpToDate => Ok("up to date".to_owned()),
        Outcome::Installed { warning: None } => Ok("installed".to_owned()),
        Outcome::Installed {
            warning: Some(warning),
        } => Ok(format!("installed; self-test warning: {warning}")),
        Outcome::Updated => Ok("updated; the old copy is kept as .previous".to_owned()),
        Outcome::Kept { reason } => Err(CoreError::message(&format!(
            "new copy not installed, the current one stays: {reason}"
        ))),
    }
}
