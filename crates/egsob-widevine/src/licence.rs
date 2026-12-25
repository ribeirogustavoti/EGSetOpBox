// SPDX-License-Identifier: GPL-3.0-only
//! Licences: the module's messages go to the stream's licence server and the answers back,
//! also later on, when the module renews a licence. The journal says how long each took
//! (Chat Master D-436).

use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use crate::WidevineError;
use crate::fetch::Fetcher;
use crate::module::{Module, ModuleEvent};
use crate::wrap::LicenceServer;

/// Longest wait for the keys of a stream.
const KEYS_TIME: Duration = Duration::from_secs(25);

/// How often the module's timers and events are looked at.
const TICK: Duration = Duration::from_millis(20);

/// The licences of the stream that is open.
pub struct Licences {
    module: Module,
    fetcher: Fetcher,
    state: Mutex<State>,
    changed: Condvar,
}

/// The sessions of the open stream.
#[derive(Debug, Default)]
struct State {
    server: LicenceServer,
    /// The numbers of the calls that asked for sessions.
    asked: Vec<u32>,
    /// The sessions, and whether each has a usable key.
    sessions: Vec<(Vec<u8>, bool)>,
    /// Why there will be no keys.
    failure: Option<String>,
}

impl State {
    /// Whether `session` is of the open stream.
    fn has(&self, session: &[u8]) -> bool {
        self.sessions.iter().any(|(id, _)| id == session)
    }
}

impl Licences {
    /// Looks after the licences of `module`, on a thread of its own, as long as the
    /// process runs.
    #[must_use]
    pub fn start(module: Module, fetcher: Fetcher) -> Arc<Self> {
        let licences = Arc::new(Self {
            module,
            fetcher,
            state: Mutex::default(),
            changed: Condvar::new(),
        });
        let worker = Arc::clone(&licences);
        thread::spawn(move || {
            loop {
                worker.module.run_timers();
                while let Some(event) = worker.module.next_event() {
                    worker.take(event);
                }
                thread::sleep(TICK);
            }
        });
        licences
    }

    /// The module, to decrypt with.
    #[must_use]
    pub fn module(&self) -> &Module {
        &self.module
    }

    /// Drops the licences of the stream before, and gets those for each of `boxes` (`pssh`
    /// boxes) from the licence server at `server`.
    ///
    /// # Errors
    ///
    /// [`WidevineError::Licence`] when a licence is refused, gives no usable key, or does
    /// not come in time.
    pub fn acquire(&self, server: &str, boxes: &[&[u8]]) -> Result<(), WidevineError> {
        let server = LicenceServer::parse(server)?;
        let start = Instant::now();
        let mut state = self.lock();
        let before = std::mem::take(&mut *state);
        for (session, _) in before.sessions {
            self.module.close_session(&session);
        }
        state.server = server;
        for pssh in boxes {
            let call = self.module.create_session(pssh);
            state.asked.push(call);
        }
        let waiting = |state: &mut State| {
            let ready = state.sessions.iter().filter(|(_, usable)| *usable).count();
            state.failure.is_none() && ready < boxes.len()
        };
        let (state, _) = (self.changed)
            .wait_timeout_while(state, KEYS_TIME, waiting)
            .unwrap_or_else(PoisonError::into_inner);
        let ready = state.sessions.iter().filter(|(_, usable)| *usable).count();
        match &state.failure {
            Some(reason) => Err(WidevineError::Licence(reason.clone())),
            None if ready < boxes.len() => {
                Err(WidevineError::Licence("it did not come in time".to_owned()))
            }
            None => {
                tracing::info!("widevine: licence {}", took(start));
                Ok(())
            }
        }
    }

    /// Acts on what the module told.
    fn take(&self, event: ModuleEvent) {
        match event {
            ModuleEvent::Session(call, id) => {
                let mut state = self.lock();
                if state.asked.contains(&call) {
                    state.sessions.push((id, false));
                } else {
                    self.module.close_session(&id);
                }
            }
            ModuleEvent::Message(session, message) => self.ask(&session, &message),
            ModuleEvent::Keys(session, usable) => self.set_keys(&session, usable > 0),
            // Calls count up, so a smaller number is of the stream before.
            ModuleEvent::Rejected(call, reason) => self.fail(&reason, |state| {
                state.asked.first().is_some_and(|first| call >= *first)
            }),
            ModuleEvent::Note(what) => tracing::info!("Widevine asks for {what}: not given"),
            ModuleEvent::Started(_) => {}
        }
    }

    /// Sends the session's message to the licence server, and its answer to the session; a
    /// message for a session that has its keys renews its licence.
    fn ask(&self, session: &[u8], message: &[u8]) {
        let (server, renewal) = {
            let state = self.lock();
            if !state.has(session) {
                return;
            }
            let usable = (state.sessions.iter()).any(|(id, usable)| id == session && *usable);
            (state.server.clone(), usable)
        };
        let start = Instant::now();
        match self.fetcher.post(&server, message) {
            Ok(answer) => {
                self.module.update_session(session, &answer);
                if renewal {
                    tracing::info!("widevine: licence renewed {}", took(start));
                }
            }
            Err(error) => self.fail(&error.to_string(), |state| state.has(session)),
        }
    }

    fn set_keys(&self, session: &[u8], usable: bool) {
        let mut state = self.lock();
        let Some(found) = state.sessions.iter_mut().find(|(id, _)| id == session) else {
            return;
        };
        found.1 = usable;
        if !usable {
            state.failure = Some("it gives no usable key".to_owned());
        }
        drop(state);
        self.changed.notify_all();
    }

    /// Records why there will be no keys, when `current` says that it is about the open
    /// stream: another one may have been opened in the meantime.
    fn fail(&self, reason: &str, current: impl Fn(&State) -> bool) {
        let mut state = self.lock();
        if !current(&state) {
            return;
        }
        tracing::warn!("Widevine licence: {reason}");
        state.failure = Some(reason.to_owned());
        drop(state);
        self.changed.notify_all();
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// `in 1.23 s` since `start`.
fn took(start: Instant) -> String {
    format!("in {:.2} s", start.elapsed().as_secs_f64())
}
