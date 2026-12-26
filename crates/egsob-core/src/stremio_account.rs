// SPDX-License-Identifier: GPL-3.0-only
//! The Stremio account (Chat Master D-478, D-479, D-483): signing in on a background thread,
//! importing the account's add-ons, and signing out. The key and the e-mail are encrypted
//! secrets; neither is ever written to the journal.

use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;

use egsob_catalog::{AccountAnswer, AuthKey, Stremio, StremioAccount};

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

/// What an import gave: the add-ons kept and how many were left out, Stremio's refusal, or
/// why Stremio could not be asked.
enum Imported {
    Addons(Vec<(String, String)>, usize),
    Refused(String),
    Failed(String),
}

/// An import of the account's add-ons being made on its own thread (D-479).
pub struct StremioImport {
    receiver: Receiver<Imported>,
}

impl StremioImport {
    /// Starts importing the add-ons of the account `store` is signed in to, from the API at
    /// `api`; `None` when it is not signed in.
    #[must_use]
    pub fn start(api: &str, store: &Store) -> Option<Self> {
        let key = AuthKey::new(store.secret(STREMIO_KEY).ok().flatten()?);
        let (sender, receiver) = mpsc::channel();
        let api = api.to_owned();
        thread::spawn(move || {
            // The receiver is gone when the import was abandoned.
            sender.send(fetch(&api, &key)).ok();
        });
        Some(Self { receiver })
    }

    /// Once the add-ons came, makes them the account's in `store` and writes `stremio
    /// account: <n> add-ons imported, <m> left out`; a refused key is forgotten (D-483);
    /// otherwise a warning, and the last list stays. `Some(true)` when the add-ons were
    /// stored, `None` while the import runs.
    #[must_use]
    pub fn poll(&self, store: &Store) -> Option<bool> {
        let imported = match self.receiver.try_recv() {
            Ok(imported) => imported,
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => Imported::Failed("the import stopped".to_owned()),
        };
        Some(match imported {
            Imported::Addons(addons, left_out) => store_addons(store, &addons, left_out),
            Imported::Refused(message) => {
                forget(store);
                log::warn(&format!("stremio account: refused: {message}; signed out"));
                false
            }
            Imported::Failed(reason) => {
                log::warn(&format!("stremio account: {reason}"));
                false
            }
        })
    }
}

/// Asks the API at `api` for the add-ons of session `key`, and keeps those that are not
/// Stremio's own and whose manifest answers (D-479), each asked on its own thread.
fn fetch(api: &str, key: &AuthKey) -> Imported {
    let addons = match StremioAccount::new(api).addons(key) {
        Ok(AccountAnswer::Done(addons)) => addons,
        Ok(AccountAnswer::Refused(message)) => return Imported::Refused(message),
        Err(error) => return Imported::Failed(error.to_string()),
    };
    let candidates: Vec<_> = addons.into_iter().filter(|a| !a.official).collect();
    let answers: Vec<bool> = thread::scope(|scope| {
        let checks: Vec<_> = (candidates.iter())
            .map(|addon| {
                scope.spawn(|| Stremio::new(&addon.url).is_some_and(|s| s.manifest().is_ok()))
            })
            .collect();
        checks
            .into_iter()
            .map(|check| check.join().unwrap_or(false))
            .collect()
    });
    let left_out = answers.iter().filter(|answers| !**answers).count();
    let kept = (candidates.into_iter().zip(answers))
        .filter_map(|(addon, answers)| answers.then_some((addon.url, addon.name)))
        .collect();
    Imported::Addons(kept, left_out)
}

/// Stores `addons` as the account's and writes how many there are; true when stored.
fn store_addons(store: &Store, addons: &[(String, String)], left_out: usize) -> bool {
    let pairs: Vec<(&str, &str)> = (addons.iter())
        .map(|(url, name)| (url.as_str(), name.as_str()))
        .collect();
    match store.mirror_stremio(&pairs) {
        Ok(()) => {
            log::info(&format!(
                "stremio account: {} add-ons imported, {left_out} left out",
                addons.len()
            ));
            true
        }
        Err(error) => {
            log::warn(&format!("stremio account: {error}"));
            false
        }
    }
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
