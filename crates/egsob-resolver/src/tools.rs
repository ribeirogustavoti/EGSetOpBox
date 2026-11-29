// SPDX-License-Identifier: GPL-3.0-only
//! The tools the box keeps up to date: release files, paths and outcomes (Chat Master D-195, D-196).

use std::path::PathBuf;
use std::time::Duration;

const YT_DLP_RELEASE: &str = "https://github.com/yt-dlp/yt-dlp/releases/latest/download/";
const DENO_RELEASE: &str = "https://github.com/denoland/deno/releases/latest/download/";

/// A tool that the box downloads and keeps up to date.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    /// Deno, yt-dlp's JavaScript runtime.
    Deno,
    /// yt-dlp.
    YtDlp,
}

impl Tool {
    /// The tool's file name.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Deno => "deno",
            Self::YtDlp => "yt-dlp",
        }
    }

    /// The release file for this machine (Pi: `aarch64`, VM: `x86_64`).
    #[must_use]
    pub fn asset(self) -> String {
        let arch = std::env::consts::ARCH;
        match self {
            Self::Deno => format!("deno-{arch}-unknown-linux-gnu.zip"),
            Self::YtDlp if arch == "aarch64" => "yt-dlp_linux_aarch64".to_owned(),
            Self::YtDlp => "yt-dlp_linux".to_owned(),
        }
    }

    /// Where the published SHA-256 of the release file is.
    #[must_use]
    pub fn sums_url(self) -> String {
        match self {
            Self::Deno => format!("{DENO_RELEASE}{}.sha256sum", self.asset()),
            Self::YtDlp => format!("{YT_DLP_RELEASE}SHA2-256SUMS"),
        }
    }

    /// Where the release file is.
    #[must_use]
    pub fn asset_url(self) -> String {
        let base = match self {
            Self::Deno => DENO_RELEASE,
            Self::YtDlp => YT_DLP_RELEASE,
        };
        format!("{base}{}", self.asset())
    }
}

/// What one update run did for a tool.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// The installed copy already has the published hash.
    UpToDate,
    /// There was no copy; one is installed now, maybe with a self-test warning.
    Installed {
        /// Why the full self-test did not pass, when it did not (D-197).
        warning: Option<String>,
    },
    /// A new copy replaced the current one, which is kept as `.previous`.
    Updated,
    /// The new copy failed its self-test; the current one stays.
    Kept {
        /// Why the new copy was not swapped in.
        reason: String,
    },
}

/// Where the tools live: `<root>/deno/deno` and `<root>/yt-dlp/yt-dlp`.
#[derive(Debug, Clone)]
pub struct ToolPaths {
    root: PathBuf,
}

impl ToolPaths {
    /// Tools under `root`, e.g. `/var/lib/egsob`.
    #[must_use]
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// The tool's directory.
    #[must_use]
    pub fn dir(&self, tool: Tool) -> PathBuf {
        self.root.join(tool.name())
    }

    /// The tool's current copy.
    #[must_use]
    pub fn binary(&self, tool: Tool) -> PathBuf {
        self.dir(tool).join(tool.name())
    }
}

/// Time limits and the channel used by yt-dlp's self-test.
#[derive(Debug, Clone, Copy)]
pub struct UpdateSettings<'a> {
    /// Limit for one HTTP download.
    pub download_timeout: Duration,
    /// Limit for one tool run.
    pub run_timeout: Duration,
    /// Channel whose live stream yt-dlp must resolve, e.g. `@euronewspt`.
    pub test_handle: &'a str,
}
