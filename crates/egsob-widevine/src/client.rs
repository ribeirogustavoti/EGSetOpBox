// SPDX-License-Identifier: GPL-3.0-only
//! The TV interface's side of the helper process (`helper.rs`): it starts it, sends it
//! commands and stops it.

use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::Duration;

use crate::WidevineError;

/// A running helper; dropping it stops the process.
#[derive(Debug)]
pub struct Client {
    process: Child,
    commands: ChildStdin,
    answers: Receiver<String>,
}

/// The local URLs of an open stream.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalStreams {
    /// The video.
    pub video: String,
    /// The audio.
    pub audio: String,
}

impl Client {
    /// Starts the helper with `command`. Its log lines go where this process's go.
    ///
    /// # Errors
    ///
    /// [`WidevineError::Io`] when it cannot be started.
    pub fn start(command: &mut Command) -> Result<Self, WidevineError> {
        let mut process = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        let (Some(commands), Some(output)) = (process.stdin.take(), process.stdout.take()) else {
            return Err(helper("it has no input or output"));
        };
        let (sender, answers) = mpsc::channel();
        thread::spawn(move || {
            for line in BufReader::new(output).lines().map_while(Result::ok) {
                if sender.send(line).is_err() {
                    break;
                }
            }
        });
        Ok(Self {
            process,
            commands,
            answers,
        })
    }

    /// Whether the process still runs.
    pub fn is_running(&mut self) -> bool {
        matches!(self.process.try_wait(), Ok(None))
    }

    /// Has the helper log at the box's `level` from now on (Chat Master D-434); it does not
    /// answer.
    ///
    /// # Errors
    ///
    /// [`WidevineError::Refused`] when `level` is not one word, [`WidevineError::Io`] when
    /// the helper has stopped.
    pub fn set_log_level(&mut self, level: &str) -> Result<(), WidevineError> {
        if level.is_empty() || level.contains(char::is_whitespace) {
            return Err(WidevineError::Refused("not a log level".to_owned()));
        }
        writeln!(self.commands, "level\t{level}")?;
        Ok(())
    }

    /// Opens the DASH stream at `manifest`, with licences from the server at `licence`,
    /// within `timeout`. The stream open before ends.
    ///
    /// # Errors
    ///
    /// [`WidevineError::Refused`] with the helper's reason when the stream cannot be opened;
    /// any other error means that the helper is of no more use.
    pub fn play(
        &mut self,
        manifest: &str,
        licence: &str,
        timeout: Duration,
    ) -> Result<LocalStreams, WidevineError> {
        if [manifest, licence]
            .iter()
            .any(|url| url.contains(char::is_control))
        {
            return Err(WidevineError::Refused("not a URL".to_owned()));
        }
        writeln!(self.commands, "play\t{manifest}\t{licence}")?;
        let answer = (self.answers.recv_timeout(timeout)).map_err(|error| match error {
            mpsc::RecvTimeoutError::Timeout => helper("it does not answer"),
            mpsc::RecvTimeoutError::Disconnected => helper("it stopped"),
        })?;
        match answer.split('\t').collect::<Vec<_>>()[..] {
            ["streams", video, audio] => Ok(LocalStreams {
                video: video.to_owned(),
                audio: audio.to_owned(),
            }),
            ["error", reason] => Err(WidevineError::Refused(reason.to_owned())),
            _ => Err(helper("its answer makes no sense")),
        }
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        // It may have ended by itself; either way nothing more is needed.
        self.process.kill().ok();
        self.process.wait().ok();
    }
}

fn helper(message: &str) -> WidevineError {
    WidevineError::Helper(message.to_owned())
}
