// SPDX-License-Identifier: GPL-3.0-only
//! Runs add-on scripts with the account that their manifest names (add-on API 2). A service's
//! session stays in memory for the next run; a refused account is not used again until it is
//! typed again, because repeated refusals lock it.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Mutex, PoisonError};

use egsob_addons::{
    Account, AddonError, Context, ScriptCall, ScriptStream, StreamHeaders, run_script,
};
use egsob_data::random_id;

use crate::error::CoreError;
use crate::live::AddonScript;
use crate::store::Store;

#[cfg(test)]
mod tests;

/// The setting that holds the box's id for services that count devices.
const DEVICE: &str = "device.id";

/// The last session of each add-on, and the account that it belongs to.
static SESSIONS: Mutex<BTreeMap<String, (Account, String)>> = Mutex::new(BTreeMap::new());

/// What a script gave: the stream, its licence server when it is protected and the headers
/// to send with it (D-465).
pub(crate) type Ran = (ScriptStream, Option<String>, StreamHeaders);

/// Runs `script`; one that names an account gets it from the store in `state_dir`.
pub(crate) fn run(state_dir: &Path, script: &AddonScript) -> Result<Ran, CoreError> {
    let AddonScript { call, account, .. } = script;
    let Some(name) = account else {
        let resolved = run_script(call, &Context::default());
        let stream = (resolved.stream).map_err(|error| failure(call, &error))?;
        return Ok((stream, None, resolved.headers));
    };
    let store = Store::open_in(state_dir)?;
    let context = context_from(&store, &call.id, name)?;
    let resolved = run_script(call, &context);
    remember(&call.id, context.account, resolved.session.clone());
    if let Err(AddonError::Told {
        reason,
        refused: true,
    }) = &resolved.stream
    {
        store.set_secret(&refused(name), reason)?;
    }
    let stream = (resolved.stream).map_err(|error| failure(call, &error))?;
    Ok((stream, resolved.licence, resolved.headers))
}

/// The secret that says why the account `name` was refused.
/// The context of the add-on `id` with the account `name` from the store in `state_dir`,
/// and the session it had last (an API 3 catalog's streams, Chat Master D-476).
pub(crate) fn context(state_dir: &Path, id: &str, name: &str) -> Result<Context, CoreError> {
    context_from(&Store::open_in(state_dir)?, id, name)
}

/// Keeps `session`, which the add-on `id` made with `account`, for its next run.
pub(crate) fn remember(id: &str, account: Account, session: String) {
    (SESSIONS.lock())
        .unwrap_or_else(PoisonError::into_inner)
        .insert(id.to_owned(), (account, session));
}

fn context_from(store: &Store, id: &str, name: &str) -> Result<Context, CoreError> {
    if let Some(reason) = store.secret(&refused(name))? {
        return Err(CoreError::message(&reason));
    }
    let secret = |field: &str| store.secret(&format!("{name}.{field}"));
    let account = Account {
        username: secret("username")?.unwrap_or_default(),
        password: secret("password")?.unwrap_or_default(),
    };
    Ok(Context {
        session: session(id, &account),
        device: device(store)?,
        account,
    })
}

fn refused(name: &str) -> String {
    format!("{name}.refused")
}

/// The secret to clear when the secret `name` is typed again: its account's refusal.
pub(crate) fn refusal_of(name: &str) -> Option<String> {
    match name.rsplit_once('.') {
        Some((account, "username" | "password")) => Some(refused(account)),
        _ => None,
    }
}

/// The last session of the add-on `id`, when it belongs to `account`.
fn session(id: &str, account: &Account) -> String {
    (SESSIONS.lock().unwrap_or_else(PoisonError::into_inner))
        .get(id)
        .filter(|(owner, _)| owner == account)
        .map_or_else(String::new, |(_, session)| session.clone())
}

/// The box's id, made at the first use.
pub(crate) fn device(store: &Store) -> Result<String, CoreError> {
    if let Some(id) = store.setting(DEVICE)? {
        return Ok(id);
    }
    let id = random_id().map_err(CoreError::service)?;
    store.set_setting(DEVICE, &id)?;
    Ok(id)
}

/// What the viewer reads: the script's own words, or which add-on failed and how.
fn failure(call: &ScriptCall, error: &AddonError) -> CoreError {
    match error {
        AddonError::Told { reason, .. } => CoreError::message(reason),
        error => CoreError::message(&format!("add-on {}: {error}", call.id)),
    }
}
