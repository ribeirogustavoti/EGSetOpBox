// SPDX-License-Identifier: GPL-3.0-only
//! Google's Widevine module, loaded from a file (Chat Master D-350). It keeps the keys; this
//! side only passes it encrypted samples and what licence servers answer.

use std::ffi::{CString, c_char};
use std::os::unix::ffi::OsStrExt as _;
use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use crate::WidevineError;
use crate::mp4::Protection;
use crate::mp4::segment::Sample;

/// Longest time the module may take to start.
const START_TIME: Duration = Duration::from_secs(10);

/// The most of a message that is read; licence requests are a few KiB.
const MAX_MESSAGE: usize = 256 * 1024;

/// The module's status for a sample that it has no key for.
const NO_KEY: i32 = 2;

unsafe extern "C" {
    fn egsob_wv_open(path: *const c_char) -> i32;
    fn egsob_wv_create_session(promise: u32, pssh: *const u8, size: u32);
    fn egsob_wv_update_session(
        promise: u32,
        session: *const u8,
        session_size: u32,
        answer: *const u8,
        size: u32,
    );
    fn egsob_wv_close_session(promise: u32, session: *const u8, size: u32);
    fn egsob_wv_run_timers();
    fn egsob_wv_next_event(
        number: *mut u32,
        session: *mut u8,
        session_size: *mut u32,
        data: *mut u8,
        size: *mut u32,
    ) -> i32;
    fn egsob_wv_decrypt(
        data: *mut u8,
        size: u32,
        key_id: *const u8,
        iv: *const u8,
        parts: *const u32,
        part_count: u32,
        cbcs: bool,
        crypt: u32,
        skip: u32,
    ) -> i32;
}

/// What the module tells.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModuleEvent {
    /// It started, or failed to.
    Started(bool),
    /// The session asked for with this number has this id.
    Session(u32, Vec<u8>),
    /// The call with this number failed, for this reason.
    Rejected(u32, String),
    /// The session's message for the licence server.
    Message(Vec<u8>, Vec<u8>),
    /// How many keys of the session are usable now.
    Keys(Vec<u8>, u32),
    /// It asked for something that is not given.
    Note(String),
}

/// What became of a sample.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decryption {
    /// It is clear now.
    Done,
    /// The module has no key for it; it is unchanged.
    NoKey,
}

/// The loaded module; a process has at most one.
#[derive(Debug)]
pub struct Module {
    calls: AtomicU32,
}

impl Module {
    /// Loads the module at `path` and waits until it has started.
    ///
    /// # Errors
    ///
    /// [`WidevineError::Module`] when it cannot be loaded, does not start, or one is
    /// loaded already.
    pub fn open(path: &Path) -> Result<Self, WidevineError> {
        let path = CString::new(path.as_os_str().as_bytes())
            .map_err(|_| module("the path has a zero byte"))?;
        // SAFETY: `path` is a C string that lives through the call.
        match unsafe { egsob_wv_open(path.as_ptr()) } {
            0 => {}
            1 => return Err(module("it is loaded already")),
            2 => return Err(module("it cannot be loaded")),
            step => return Err(module(&format!("it does not fit this egsob (step {step})"))),
        }
        let opened = Self {
            calls: AtomicU32::new(1),
        };
        let started = Instant::now();
        while started.elapsed() < START_TIME {
            match opened.next_event() {
                Some(ModuleEvent::Started(true)) => return Ok(opened),
                Some(ModuleEvent::Started(false)) => return Err(module("it did not start")),
                Some(_) => {}
                None => {
                    opened.run_timers();
                    thread::sleep(Duration::from_millis(5));
                }
            }
        }
        Err(module("it did not start in time"))
    }

    /// Asks for a session for `pssh`; returns the call's number, which
    /// [`ModuleEvent::Session`] or [`ModuleEvent::Rejected`] then names.
    pub fn create_session(&self, pssh: &[u8]) -> u32 {
        let call = self.next_call();
        // SAFETY: the pointer and the length are those of `pssh`.
        unsafe { egsob_wv_create_session(call, pssh.as_ptr(), length(pssh)) };
        call
    }

    /// Gives the licence server's `answer` to `session`; returns the call's number.
    pub fn update_session(&self, session: &[u8], answer: &[u8]) -> u32 {
        let call = self.next_call();
        // SAFETY: each pointer and length are those of one slice.
        unsafe {
            egsob_wv_update_session(
                call,
                session.as_ptr(),
                length(session),
                answer.as_ptr(),
                length(answer),
            );
        }
        call
    }

    /// Closes `session`; its keys are gone.
    pub fn close_session(&self, session: &[u8]) {
        let call = self.next_call();
        // SAFETY: the pointer and the length are those of `session`.
        unsafe { egsob_wv_close_session(call, session.as_ptr(), length(session)) };
    }

    /// Runs the module's timers that are due; call it often.
    pub fn run_timers(&self) {
        // SAFETY: `self` exists, so the module is loaded.
        unsafe { egsob_wv_run_timers() };
    }

    /// The next thing the module told, if any.
    #[must_use]
    pub fn next_event(&self) -> Option<ModuleEvent> {
        let (mut session, mut data) = (vec![0; 256], vec![0; MAX_MESSAGE]);
        let (mut session_size, mut size) = (length(&session), length(&data));
        let mut number = 0;
        // SAFETY: each pointer comes with the size of its buffer, which the call keeps to.
        let kind = unsafe {
            egsob_wv_next_event(
                &raw mut number,
                session.as_mut_ptr(),
                &raw mut session_size,
                data.as_mut_ptr(),
                &raw mut size,
            )
        };
        if kind != 0 && (session_size as usize > session.len() || size as usize > data.len()) {
            return Some(ModuleEvent::Note("a message that is too long".to_owned()));
        }
        session.truncate(session_size as usize);
        data.truncate(size as usize);
        event(kind, number, session, data)
    }

    /// Decrypts `sample` in `segment`, in place.
    ///
    /// # Errors
    ///
    /// [`WidevineError::Module`] when the module fails, or the sample is outside `segment`
    /// or does not match its parts.
    pub fn decrypt(
        &self,
        segment: &mut [u8],
        sample: &Sample,
        protection: &Protection,
    ) -> Result<Decryption, WidevineError> {
        let data = (segment.get_mut(sample.bytes.clone()))
            .ok_or_else(|| module("a sample is outside its segment"))?;
        let parts: Vec<u32> = (sample.parts.iter())
            .flat_map(|(clear, encrypted)| [*clear, *encrypted])
            .collect();
        let total: u64 = parts.iter().map(|part| u64::from(*part)).sum();
        if !parts.is_empty() && total != data.len() as u64 {
            return Err(module("a sample does not match its parts"));
        }
        // SAFETY: `data` and `parts` come with their own lengths, the key id and the IV are
        // 16 bytes, and the parts add up to the sample's size.
        let status = unsafe {
            egsob_wv_decrypt(
                data.as_mut_ptr(),
                length(data),
                protection.key_id.as_ptr(),
                sample.iv.as_ptr(),
                parts.as_ptr(),
                length(&sample.parts),
                protection.scheme == "cbcs",
                protection.pattern.0,
                protection.pattern.1,
            )
        };
        match status {
            0 => Ok(Decryption::Done),
            NO_KEY => Ok(Decryption::NoKey),
            status => Err(module(&format!("a sample failed (status {status})"))),
        }
    }

    fn next_call(&self) -> u32 {
        self.calls.fetch_add(1, Ordering::Relaxed)
    }
}

/// The event of `kind`, the numbers of `egsob::Kind` in `host.h`; `None` for 0.
fn event(kind: i32, number: u32, session: Vec<u8>, data: Vec<u8>) -> Option<ModuleEvent> {
    let text = |data: Vec<u8>| String::from_utf8_lossy(&data).into_owned();
    Some(match kind {
        0 => return None,
        1 => ModuleEvent::Started(number == 1),
        2 => ModuleEvent::Session(number, session),
        3 => ModuleEvent::Rejected(number, text(data)),
        4 => ModuleEvent::Message(session, data),
        5 => ModuleEvent::Keys(session, number),
        _ => ModuleEvent::Note(text(data)),
    })
}

/// The length of `items` for the C++ side; none here comes near 4 GiB.
fn length<T>(items: &[T]) -> u32 {
    u32::try_from(items.len()).unwrap_or(u32::MAX)
}

fn module(message: &str) -> WidevineError {
    WidevineError::Module(message.to_owned())
}
