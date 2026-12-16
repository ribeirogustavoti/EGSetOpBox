// SPDX-License-Identifier: GPL-3.0-only
//! What a script of add-on API 2 may know about the box: the account that its manifest names,
//! the box's device id and the session that its last run kept.

use std::cell::RefCell;
use std::fmt;
use std::rc::Rc;

use rhai::Engine;

/// The session while a script runs.
pub(super) type SessionCell = Rc<RefCell<String>>;

/// A user name and a password.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Account {
    /// The user name, often an e-mail address.
    pub username: String,
    /// The password.
    pub password: String,
}

/// What the box gives to a script's run; all of it is secret.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Context {
    /// The account that the manifest names.
    pub account: Account,
    /// The box's id for services that count devices.
    pub device: String,
    /// What the last run kept; empty at first.
    pub session: String,
}

impl Context {
    pub(super) fn session_cell(&self) -> SessionCell {
        Rc::new(RefCell::new(self.session.clone()))
    }
}

impl fmt::Debug for Account {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Account")
    }
}

impl fmt::Debug for Context {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Context")
    }
}

/// Adds `username()`, `password()`, `device_id()`, `session()` and `keep_session(text)`.
pub(super) fn register(engine: &mut Engine, context: &Context, session: &SessionCell) {
    let Account { username, password } = context.account.clone();
    let device = context.device.clone();
    engine.register_fn("username", move || username.clone());
    engine.register_fn("password", move || password.clone());
    engine.register_fn("device_id", move || device.clone());
    let kept = Rc::clone(session);
    engine.register_fn("session", move || kept.borrow().clone());
    let kept = Rc::clone(session);
    engine.register_fn("keep_session", move |text: &str| {
        text.clone_into(&mut kept.borrow_mut());
    });
}
