// SPDX-License-Identifier: GPL-3.0-only
//! Runs a tool with a time limit and collects what it prints (Chat Master D-198).

use std::io::Read;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::error::ResolverError;

/// How often a running tool is checked.
const POLL: Duration = Duration::from_millis(100);

/// Runs `program` with `args`; returns its standard output when it exits with success
/// within `timeout`. A tool still running after `timeout` is killed.
///
/// # Errors
///
/// [`ResolverError::Tool`] when it cannot start or fails (with the last line of its
/// standard error), [`ResolverError::Timeout`] when it runs too long.
pub fn run_with_timeout(
    program: &Path,
    args: &[&str],
    timeout: Duration,
) -> Result<String, ResolverError> {
    let command = program
        .file_name()
        .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
    let tool_error = |message: String| ResolverError::Tool {
        command: command.clone(),
        message,
    };
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| tool_error(error.to_string()))?;
    let stdout = read_in_background(child.stdout.take());
    let stderr = read_in_background(child.stderr.take());
    let succeeded = wait(&mut child, timeout).map_err(|error| tool_error(error.to_string()))?;
    let Some(succeeded) = succeeded else {
        return Err(ResolverError::Timeout { command });
    };
    let out = joined(stdout);
    if succeeded {
        return Ok(out);
    }
    let err = joined(stderr);
    let last = err.lines().rev().find(|line| !line.trim().is_empty());
    Err(tool_error(last.unwrap_or("failed").to_owned()))
}

/// Waits for `child` up to `timeout`: `Some(success)` when it exited, `None` when it was
/// killed for running too long.
fn wait(child: &mut Child, timeout: Duration) -> std::io::Result<Option<bool>> {
    let deadline = Instant::now() + timeout;
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(Some(status.success()));
        }
        if Instant::now() >= deadline {
            child.kill()?;
            child.wait()?;
            return Ok(None);
        }
        thread::sleep(POLL);
    }
}

/// Reads a pipe to its end in a thread, so that a full pipe never blocks the tool.
fn read_in_background(pipe: Option<impl Read + Send + 'static>) -> Option<JoinHandle<String>> {
    let mut pipe = pipe?;
    Some(thread::spawn(move || {
        let mut text = String::new();
        let _ = pipe.read_to_string(&mut text);
        text
    }))
}

/// The text a background reader collected; empty when there was none.
fn joined(reader: Option<JoinHandle<String>>) -> String {
    reader
        .and_then(|handle| handle.join().ok())
        .unwrap_or_default()
}
