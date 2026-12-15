// SPDX-License-Identifier: GPL-3.0-only
//! Widevine streams (Chat Master D-350, D-354): a helper process holds Google's module and
//! gives the player clear streams on 127.0.0.1.

use std::io;
use std::path::Path;
use std::process::Command;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use egsob_widevine::client::Client;
use egsob_widevine::{WidevineError, helper};

use crate::error::CoreError;
use crate::live::Stream;

/// Google's module on the box (D-354).
const MODULE_PATH: &str = "/var/lib/egsob/widevine/libwidevinecdm.so";

/// Longest wait for a stream to open.
const OPEN_TIME: Duration = Duration::from_secs(60);

/// The running helper; it starts with the first stream and stays.
static HELPER: Mutex<Option<Client>> = Mutex::new(None);

/// A DASH stream protected by Widevine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WidevineStream {
    /// The manifest's URL.
    pub manifest: String,
    /// The licence server's URL.
    pub licence: String,
}

/// Opens `stream` with the module at `module`, which takes seconds; the Widevine stream
/// open before ends.
pub(crate) fn open(module: &Path, stream: &WidevineStream) -> Result<Stream, CoreError> {
    if !module.exists() {
        return Err(CoreError::message("Widevine is not installed"));
    }
    let mut helper = HELPER.lock().unwrap_or_else(PoisonError::into_inner);
    let mut client = match helper.take() {
        Some(client) => client,
        None => start(module)?,
    };
    let result = client.play(&stream.manifest, &stream.licence, OPEN_TIME);
    // After any other error the helper is of no use: it stops here, and the next stream
    // starts a new one.
    if matches!(result, Ok(_) | Err(WidevineError::Refused(_))) {
        *helper = Some(client);
    }
    let streams = result.map_err(CoreError::service)?;
    Ok(Stream {
        video: streams.video,
        audio: Some(streams.audio),
    })
}

/// Starts this program again as the helper.
fn start(module: &Path) -> Result<Client, CoreError> {
    let program = std::env::current_exe().map_err(CoreError::service)?;
    Client::start(Command::new(program).arg("--widevine").arg(module)).map_err(CoreError::service)
}

/// The box's module.
pub(crate) fn module_path() -> &'static Path {
    Path::new(MODULE_PATH)
}

/// Runs this process as the helper, with the module at `path`, until its standard input
/// ends: commands come there and answers go to the standard output.
///
/// # Errors
///
/// When the module does not start, or the standard output is closed.
pub fn run_widevine(path: &Path) -> Result<(), CoreError> {
    helper::run(path, io::stdin().lock(), io::stdout().lock()).map_err(CoreError::service)
}
