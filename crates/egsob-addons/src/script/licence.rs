// SPDX-License-Identifier: GPL-3.0-only
//! A stream's licence server as a script names it (Chat Master D-476): an HTTPS URL, or
//! `#{ url, headers, body, answer }` for a server that takes the message in base64 inside a
//! JSON body (`{challenge}` marks where) and gives the licence at the path `answer` of its
//! JSON answer. The helper gets the map as one line of JSON.

use rhai::{Dynamic, Map};
use serde_json::{Value, json};

use crate::AddonError;

/// Where `{challenge}` goes in a JSON body.
const CHALLENGE: &str = "{challenge}";

/// The licence server that `value` names, as the helper reads it.
pub(crate) fn licence(function: &str, value: &Dynamic) -> Result<String, AddonError> {
    let refused = |why: &str| AddonError::Script(format!("{function}: licence {why}"));
    let https = |text: String| {
        (text.starts_with("https://") && !text.contains(char::is_whitespace))
            .then_some(text)
            .ok_or_else(|| refused("is not an HTTPS URL"))
    };
    let Some(map) = value.read_lock::<Map>() else {
        return https(value.to_string());
    };
    let text = |name: &str| map.get(name).map(ToString::to_string);
    let url = https(text("url").unwrap_or_default())?;
    let body = (text("body").filter(|body| body.contains(CHALLENGE)))
        .ok_or_else(|| refused("has no body with {challenge}"))?;
    let answer = (text("answer").filter(|answer| !answer.is_empty()))
        .ok_or_else(|| refused("has no answer"))?;
    let headers: serde_json::Map<String, Value> = (map.get("headers"))
        .and_then(|headers| headers.read_lock::<Map>().map(|m| m.clone()))
        .unwrap_or_default()
        .into_iter()
        .map(|(name, value)| (name.to_string(), Value::String(value.to_string())))
        .collect();
    let line = json!({ "url": url, "headers": headers, "body": body, "answer": answer });
    Ok(line.to_string())
}
