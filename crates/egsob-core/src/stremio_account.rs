// SPDX-License-Identifier: GPL-3.0-only
//! The Stremio account (Chat Master D-478, D-483): signing in on a background thread and
//! signing out. The key and the e-mail are encrypted
//! secrets; neither is ever written to the journal.

use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;

use egsob_catalog::{AccountAnswer, AuthKey, StremioAccount};

use crate::log;
use crate::store::Store;

/// Stremio's API.
pub const STREMIO_API: &str = egsob_catalog::STREMIO_API;

/// The secret that holds the session's key (D-478).
pub const STREMIO_KEY: &str = "stremio.auth_key";

/// The secret that holds the account's e-mail.
pub const STREMIO_EMAIL: &str = "stremio.email";

/// What a sign-in gave: the key, Stremio's refusal, or why Stremio could not be asked.
type SignedIn = Result<AccountAnswer<AuthKey>, String>;

/// A sign-in being made: Stremio is asked on its own thread.
pub struct StremioSignIn {
    email: String,
    receiver: Receiver<SignedIn>,
}

impl StremioSignIn {
    /// Starts signing in to the API at `api` ([`STREMIO_API`]) with `email` and
    /// `password`.
    #[must_use]
    pub fn start(api: &str, email: &str, password: &str) -> Self {
        let (sender, receiver) = mpsc::channel();
        let (api, email_sent, password) = (api.to_owned(), email.to_owned(), password.to_owned());
        thread::spawn(move || {
            let answer = StremioAccount::new(&api).sign_in(&email_sent, &password);
            // The receiver is gone when the sign-in was abandoned.
            sender.send(answer.map_err(|error| error.to_string())).ok();
        });
        Self {
            email: email.trim().to_owned(),
            receiver,
        }
    }

    /// Once Stremio answered, keeps the key and the e-mail in `store` and writes `stremio
    /// account: signed in`, or `warning: stremio account: <reason>`; `Some(true)` when signed
    /// in, `None` while Stremio is being asked.
    #[must_use]
    pub fn poll(&self, store: &Store) -> Option<bool> {
        let answer = match self.receiver.try_recv() {
            Ok(answer) => answer,
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => Err("the sign-in stopped".to_owned()),
        };
        let kept = answer.and_then(|answer| match answer {
            AccountAnswer::Done(key) => keep(store, &key, &self.email),
            AccountAnswer::Refused(message) => Err(format!("refused: {message}")),
        });
        Some(match kept {
            Ok(()) => {
                log::info("stremio account: signed in");
                true
            }
            Err(reason) => {
                log::warn(&format!("stremio account: {reason}"));
                false
            }
        })
    }
}

/// Keeps `key` and `email` in `store`.
fn keep(store: &Store, key: &AuthKey, email: &str) -> Result<(), String> {
    (store.set_secret(STREMIO_KEY, key.as_str()))
        .and_then(|()| store.set_secret(STREMIO_EMAIL, email))
        .map_err(|error| error.to_string())
}

/// The e-mail of the account the box is signed in to, if it is (D-478).
#[must_use]
pub fn stremio_account(store: &Store) -> Option<String> {
    let key = store.secret(STREMIO_KEY).ok().flatten()?;
    let email = store.secret(STREMIO_EMAIL).ok().flatten();
    (!key.is_empty()).then(|| email.unwrap_or_default())
}

/// Signs the box out of the account (D-483): the key and the e-mail are forgotten, the
/// imported add-ons stay, and Stremio is told on its own thread; writes `stremio account:
/// signed out`.
pub fn stremio_sign_out(api: &str, store: &Store) {
    if let Some(key) = store.secret(STREMIO_KEY).ok().flatten() {
        let api = api.to_owned();
        thread::spawn(move || {
            // A session Stremio no longer knows is out already; nothing else can be done.
            StremioAccount::new(&api).sign_out(&AuthKey::new(key)).ok();
        });
    }
    forget(store);
    log::info("stremio account: signed out");
}

/// Forgets the key and the e-mail.
fn forget(store: &Store) {
    for name in [STREMIO_KEY, STREMIO_EMAIL] {
        if let Err(error) = store.clear_secret(name) {
            log::warn(&format!("secret {name}: {error}"));
        }
    }
}
