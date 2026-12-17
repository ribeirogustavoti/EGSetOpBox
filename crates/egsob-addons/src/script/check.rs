// SPDX-License-Identifier: GPL-3.0-only
//! Checks an add-on's script before an update of it is used: it compiles, and it has the
//! functions that its channels and its test name (Chat Master D-370).

use std::time::Instant;

use super::{ScriptCall, engine, source};
use crate::AddonError;

/// Checks that the script of `call` compiles and defines each of `functions` without
/// arguments. Nothing runs, so this needs no network.
///
/// # Errors
///
/// [`AddonError::Invalid`] or [`AddonError::Io`] as when it runs, and
/// [`AddonError::Script`] when it does not compile or lacks one of `functions`.
pub fn check_script(call: &ScriptCall, functions: &[&str]) -> Result<(), AddonError> {
    let text = source(call)?;
    let ast = (engine(call, Instant::now()).compile(text))
        .map_err(|error| AddonError::Script(format!("{}: {error}", call.entry)))?;
    for function in functions {
        let defined = (ast.iter_functions())
            .any(|defined| defined.name == *function && defined.params.is_empty());
        if !defined {
            return Err(AddonError::Script(format!(
                "{}: there is no function {function}()",
                call.entry
            )));
        }
    }
    Ok(())
}
