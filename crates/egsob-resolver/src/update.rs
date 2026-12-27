// SPDX-License-Identifier: GPL-3.0-only
//! Updating one tool: compare, download, self-test, swap (Chat Master D-196, D-197).

use std::fs;
use std::path::Path;
use std::time::Duration;

use crate::error::ResolverError;
use crate::fetch::{download_verified, fetch_text, published_sha256, sha256_of_file};
use crate::install::{make_executable, read_hash_file, swap_in, take_over, write_hash_file};
use crate::process::run_with_timeout;
use crate::tools::{Outcome, Tool, ToolPaths, UpdateSettings};
use crate::unpack::extract_file;
use crate::youtube::resolve_live;

/// Updates `tool` when its published hash differs from the installed copy's.
///
/// # Errors
///
/// When the tool's directory cannot be made writable (D-503), the sums or the file cannot be
/// fetched or checked, the new copy cannot be put in place, or a first install fails
/// `--version`. The current copy then stays.
pub fn update(
    tool: Tool,
    paths: &ToolPaths,
    settings: &UpdateSettings<'_>,
) -> Result<Outcome, ResolverError> {
    let dir = paths.dir(tool);
    fs::create_dir_all(&dir).map_err(|error| ResolverError::io(&dir, error))?;
    take_over(&dir)?;
    let asset = tool.asset();
    let sums = fetch_text(&tool.sums_url(), settings.download_timeout)?;
    let expected =
        published_sha256(&sums, &asset).ok_or_else(|| ResolverError::MissingChecksum {
            name: asset.clone(),
        })?;
    let current = paths.binary(tool);
    if installed_sha256(tool, &current, &dir)?.as_deref() == Some(expected.as_str()) {
        return Ok(Outcome::UpToDate);
    }
    let new = dir.join(format!("{}.new", tool.name()));
    fetch_new(tool, &dir, &new, &expected, settings.download_timeout)?;
    let first = !current.exists();
    match self_test(tool, &new, paths, settings) {
        Ok(()) => install(tool, &new, &current, &expected, None, first),
        Err(SelfTestFailure::Resolve(error)) if first => install(
            tool,
            &new,
            &current,
            &expected,
            Some(error.to_string()),
            first,
        ),
        Err(SelfTestFailure::Version(error) | SelfTestFailure::Resolve(error)) => {
            fs::remove_file(&new).map_err(|io| ResolverError::io(&new, io))?;
            if first {
                return Err(error);
            }
            Ok(Outcome::Kept {
                reason: error.to_string(),
            })
        }
    }
}

/// Which part of the self-test failed.
enum SelfTestFailure {
    /// `--version` failed: the copy does not run.
    Version(ResolverError),
    /// yt-dlp runs but could not resolve the test channel's live stream.
    Resolve(ResolverError),
}

/// The hash to compare with the published one: the binary's for yt-dlp, the stored hash of
/// the verified zip for deno; `None` when nothing is installed.
fn installed_sha256(
    tool: Tool,
    current: &Path,
    dir: &Path,
) -> Result<Option<String>, ResolverError> {
    if !current.exists() {
        return Ok(None);
    }
    match tool {
        Tool::Deno => read_hash_file(&dir.join("deno.zip.sha256")),
        Tool::YtDlp => sha256_of_file(current).map(Some),
    }
}

/// Downloads and verifies the release file and leaves the executable at `new`.
fn fetch_new(
    tool: Tool,
    dir: &Path,
    new: &Path,
    expected: &str,
    timeout: Duration,
) -> Result<(), ResolverError> {
    let download = dir.join(tool.asset());
    download_verified(&tool.asset_url(), &download, expected, timeout)?;
    match tool {
        Tool::Deno => {
            extract_file(&download, "deno", new)?;
            fs::remove_file(&download).map_err(|error| ResolverError::io(&download, error))?;
        }
        Tool::YtDlp => {
            fs::rename(&download, new).map_err(|error| ResolverError::io(&download, error))?;
        }
    }
    make_executable(new)
}

/// Runs the new copy's self-test (D-197).
fn self_test(
    tool: Tool,
    new: &Path,
    paths: &ToolPaths,
    settings: &UpdateSettings<'_>,
) -> Result<(), SelfTestFailure> {
    run_with_timeout(new, &["--version"], settings.run_timeout)
        .map_err(SelfTestFailure::Version)?;
    if tool == Tool::YtDlp {
        let deno = paths.binary(Tool::Deno);
        resolve_live(new, &deno, settings.test_handle, settings.run_timeout)
            .map_err(SelfTestFailure::Resolve)?;
    }
    Ok(())
}

/// Swaps the tested copy in and, for deno, records its zip's hash next to it.
fn install(
    tool: Tool,
    new: &Path,
    current: &Path,
    expected: &str,
    warning: Option<String>,
    first: bool,
) -> Result<Outcome, ResolverError> {
    swap_in(new, current)?;
    if tool == Tool::Deno {
        write_hash_file(&current.with_file_name("deno.zip.sha256"), expected)?;
    }
    if first {
        return Ok(Outcome::Installed { warning });
    }
    Ok(Outcome::Updated)
}
