// SPDX-License-Identifier: GPL-3.0-only
//! A licence server, as `egsob` names it to the helper (Chat Master D-476): a URL that
//! takes the module's message as it is, or one line of JSON for a server that wants the
//! message in base64 inside a JSON body, with headers of its own, and gives the licence in
//! base64 at a path of its JSON answer.

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde_json::Value;

use crate::WidevineError;

/// What stands for the module's message, in base64, in [`LicenceServer::body`].
pub const CHALLENGE: &str = "{challenge}";

/// Where the helper asks for licences.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LicenceServer {
    /// The URL; the add-on checked that it is HTTPS.
    pub url: String,
    /// The headers sent with each request, e.g. a service's `authorization`.
    pub headers: Vec<(String, String)>,
    /// The JSON body, with [`CHALLENGE`] in it; `None` sends the message as it is.
    pub body: Option<String>,
    /// The names that lead to the licence in the JSON answer.
    pub answer: Vec<String>,
}

impl LicenceServer {
    /// Reads `text`: a URL, or `{"url", "headers", "body", "answer"}`, where
    /// `answer` is a path such as `data.drm_license_v_2.license`.
    ///
    /// # Errors
    ///
    /// [`WidevineError::Refused`] when `text` is JSON without a URL, a body with
    /// [`CHALLENGE`] or an answer.
    pub fn parse(text: &str) -> Result<Self, WidevineError> {
        if !text.starts_with('{') {
            return Ok(Self {
                url: text.to_owned(),
                ..Self::default()
            });
        }
        let value: Value = serde_json::from_str(text).map_err(|_| refused("not JSON"))?;
        let field = |name: &str| value.get(name).and_then(Value::as_str);
        let body = field("body").filter(|body| body.contains(CHALLENGE));
        let answer = field("answer").filter(|answer| !answer.is_empty());
        let (Some(url), Some(body), Some(answer)) = (field("url"), body, answer) else {
            return Err(refused("no URL, no body with {challenge}, or no answer"));
        };
        let headers = (value.get("headers").and_then(Value::as_object)).map_or_default(|headers| {
            (headers.iter())
                .filter_map(|(name, value)| Some((name.clone(), value.as_str()?.to_owned())))
                .collect()
        });
        Ok(Self {
            url: url.to_owned(),
            headers,
            body: Some(body.to_owned()),
            answer: answer.split('.').map(str::to_owned).collect(),
        })
    }

    /// The request's body and content type for the module's `message`.
    #[must_use]
    pub fn request(&self, message: &[u8]) -> (Vec<u8>, &'static str) {
        match &self.body {
            Some(body) => {
                let body = body.replace(CHALLENGE, &STANDARD.encode(message));
                (body.into_bytes(), "application/json")
            }
            None => (message.to_vec(), "application/octet-stream"),
        }
    }

    /// The licence in the server's `answer`.
    ///
    /// # Errors
    ///
    /// [`WidevineError::Licence`] when a JSON answer has no licence in base64 at
    /// [`LicenceServer::answer`]; its own `message` is told when it has one.
    pub fn licence(&self, answer: Vec<u8>) -> Result<Vec<u8>, WidevineError> {
        if self.body.is_none() {
            return Ok(answer);
        }
        let value: Value = serde_json::from_slice(&answer)
            .map_err(|_| WidevineError::Licence("the answer is not JSON".to_owned()))?;
        let found = (self.answer.iter()).try_fold(&value, |value, name| value.get(name));
        match found.and_then(Value::as_str) {
            Some(text) => STANDARD
                .decode(text)
                .map_err(|_| WidevineError::Licence("the licence is not base64".to_owned())),
            None => Err(WidevineError::Licence(told(&value))),
        }
    }
}

/// What a JSON answer without a licence says: the first `message` in it.
fn told(value: &Value) -> String {
    fn find(value: &Value) -> Option<&str> {
        match value {
            Value::Object(map) => {
                (map.get("message").and_then(Value::as_str)).or_else(|| map.values().find_map(find))
            }
            Value::Array(items) => items.iter().find_map(find),
            _ => None,
        }
    }
    find(value).map_or_else(|| "the answer has no licence".to_owned(), str::to_owned)
}

fn refused(why: &str) -> WidevineError {
    WidevineError::Refused(format!("licence server: {why}"))
}

#[cfg(test)]
mod tests;
