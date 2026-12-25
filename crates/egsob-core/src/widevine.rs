// SPDX-License-Identifier: GPL-3.0-only
//! Widevine streams (Chat Master D-350, D-354): a helper process holds Google's module and
//! gives the player clear streams on 127.0.0.1.

use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError, Weak};
use std::thread;
use std::time::{Duration, Instant, SystemTime};
use std::{fs, io};

use egsob_widevine::client::Client;
use egsob_widevine::{WidevineError, helper};

use crate::clock;
use crate::error::CoreError;
use crate::live::Stream;
use crate::log;

pub(crate) mod module;

pub use module::{fetch_widevine_licence, install_widevine, widevine_needs_licence};

/// Google's module on the box (D-354).
const MODULE_PATH: &str = "/var/lib/egsob/widevine/libwidevinecdm.so";

/// Longest wait for a stream to open.
const OPEN_TIME: Duration = Duration::from_secs(60);

/// The smallest jump of the box's clock after which the helper is replaced.
const CLOCK_JUMP: Duration = Duration::from_secs(5);

/// The running helper, which stays between streams.
static HELPER: Mutex<Option<Running>> = Mutex::new(None);

/// Whether a stream waits for the box's clock (D-435).
static WAITING: AtomicBool = AtomicBool::new(false);

/// The box's log level, for the helper (D-434); `None` until it is known.
static LOG_LEVEL: Mutex<Option<String>> = Mutex::new(None);

struct Running {
    client: Client,
    /// When its module was put on the box: an update brings another one.
    module: Option<SystemTime>,
    started: Moment,
    /// The log level it was given.
    level: Option<String>,
}

/// A moment on the box's clock, which can be put right, and on the steady one.
#[derive(Debug, Clone, Copy)]
struct Moment {
    clock: SystemTime,
    steady: Instant,
}

impl Moment {
    fn now() -> Self {
        Self {
            clock: SystemTime::now(),
            steady: Instant::now(),
        }
    }

    /// Whether the box's clock jumped between this moment and the later one `now`.
    fn jumped(self, now: Self) -> bool {
        let expected = self.clock + now.steady.duration_since(self.steady);
        (now.clock.duration_since(expected)).unwrap_or_else(|early| early.duration()) > CLOCK_JUMP
    }
}

/// A DASH stream protected by Widevine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WidevineStream {
    /// The manifest's URL.
    pub manifest: String,
    /// The licence server's URL.
    pub licence: String,
}

/// Opens `stream` with the module at `module`, which takes seconds; the Widevine stream
/// open before ends. Nothing is opened once `wanted` has no owner left: the viewer has gone on,
/// and the stream open by then may be the one that plays.
pub(crate) fn open(
    module: &Path,
    stream: &WidevineStream,
    wanted: &Weak<()>,
) -> Result<Stream, CoreError> {
    if !module.exists() {
        return Err(CoreError::message("Widevine is not installed"));
    }
    WAITING.store(!clock::clock_synchronised(), Ordering::Release);
    let synchronised = clock::wait(|| wanted.strong_count() > 0);
    WAITING.store(false, Ordering::Release);
    if !synchronised {
        return Err(CoreError::message("the channel is no longer wanted"));
    }
    let mut helper = HELPER.lock().unwrap_or_else(PoisonError::into_inner);
    if wanted.strong_count() == 0 {
        return Err(CoreError::message("the channel is no longer wanted"));
    }
    let mut running = keep_or_start(helper.take(), module)?;
    give_level(&mut running, box_level().as_deref());
    let result = (running.client).play(&stream.manifest, &stream.licence, OPEN_TIME);
    // After any other error the helper is of no use: it stops here, and the next stream
    // starts a new one.
    if matches!(result, Ok(_) | Err(WidevineError::Refused(_))) {
        *helper = Some(running);
    }
    let streams = result.map_err(CoreError::service)?;
    Ok(Stream {
        video: streams.video,
        audio: Some(streams.audio),
        ..Stream::default()
    })
}

/// Whether a protected stream waits for the box's clock to be synchronised before it opens
/// (D-435).
#[must_use]
pub fn widevine_waits_for_clock() -> bool {
    WAITING.load(Ordering::Acquire)
}

/// Starts the helper when the box has the module, so that the first stream does not wait
/// for it (D-353), once the box's clock is synchronised (D-435): on its own thread, at once.
pub fn start_widevine_helper() {
    thread::spawn(|| {
        if clock::wait(|| true) {
            start_helper();
        }
    });
}

fn start_helper() {
    let module = module_path();
    if !module.exists() {
        return;
    }
    let mut helper = HELPER.lock().unwrap_or_else(PoisonError::into_inner);
    match keep_or_start(helper.take(), module) {
        Ok(mut running) => {
            give_level(&mut running, box_level().as_deref());
            *helper = Some(running);
        }
        Err(error) => log::warn(&format!("Widevine helper: {error}")),
    }
}

/// Has the helper log at the box's `level` (`error`, `warn`, `info` or `debug`) from now on
/// (D-434); a helper that is busy opening a stream gets it before its next one.
pub fn set_widevine_log_level(level: &str) {
    *LOG_LEVEL.lock().unwrap_or_else(PoisonError::into_inner) = Some(level.to_owned());
    if let Ok(mut helper) = HELPER.try_lock()
        && let Some(running) = helper.as_mut()
    {
        give_level(running, Some(level));
    }
}

fn box_level() -> Option<String> {
    LOG_LEVEL
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
}

/// Sends `level` to the helper unless it has it already.
fn give_level(running: &mut Running, level: Option<&str>) {
    let Some(level) = level.filter(|level| running.level.as_deref() != Some(*level)) else {
        return;
    };
    match running.client.set_log_level(level) {
        Ok(()) => running.level = Some(level.to_owned()),
        Err(error) => log::warn(&format!("Widevine helper: log level: {error}")),
    }
}

/// `helper` when it still runs, with the module now at `module`; else a new one, which is
/// this program started again. Google's module becomes very slow when the clock jumps while
/// it runs, as it does when a Pi has started (Chat Master D-415), so that takes a new one too.
fn keep_or_start(helper: Option<Running>, module: &Path) -> Result<Running, CoreError> {
    let installed = fs::metadata(module).and_then(|file| file.modified()).ok();
    let started = Moment::now();
    if let Some(mut running) = helper
        && running.module == installed
        && running.client.is_running()
    {
        if !running.started.jumped(started) {
            return Ok(running);
        }
        log::info("the clock was put right: new Widevine helper");
    }
    let program = std::env::current_exe().map_err(CoreError::service)?;
    let client = Client::start(Command::new(program).arg("--widevine").arg(module))
        .map_err(CoreError::service)?;
    Ok(Running {
        client,
        module: installed,
        started,
        level: None,
    })
}

/// The box's module.
pub(crate) fn module_path() -> &'static Path {
    Path::new(MODULE_PATH)
}

/// Runs this process as the helper, with the module at `path`, until its standard input
/// ends: commands come there and answers go to the standard output; it logs at the level
/// egsob gives it (D-434).
///
/// # Errors
///
/// When the module does not start, or the standard output is closed.
pub fn run_widevine(path: &Path) -> Result<(), CoreError> {
    helper::run_with(
        path,
        io::stdin().lock(),
        io::stdout().lock(),
        log::set_level,
    )
    .map_err(CoreError::service)
}

#[cfg(test)]
mod tests;
