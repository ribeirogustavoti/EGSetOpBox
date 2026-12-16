// SPDX-License-Identifier: GPL-3.0-only
//! The scripts' HTTP functions (Chat Master D-46, D-287): `http_get(url[, headers])` and
//! `http_post(url, body[, headers])` return the response body as a string. Only HTTPS to
//! the hosts in the add-on's `net_allow`, without redirects, within 10 s and 2 MiB. Cookies
//! are kept during one run. `http_send(#{ url, headers, form, body })` returns `#{ status, body }` also when the server refuses. Errors name only the host: a URL
//! can hold a token.

use std::fmt::Write as _;
use std::rc::Rc;
use std::time::Duration;

use rhai::{Dynamic, Engine, EvalAltResult, Map};
use ureq::http::Uri;

/// Longest time one request may take.
const TIMEOUT: Duration = Duration::from_secs(10);
/// Largest response body, in bytes (2 MiB).
const MAX_BODY: u64 = 2 << 20;

type ScriptResult = Result<String, Box<EvalAltResult>>;

/// Adds the HTTP functions to `engine`, allowed to reach the hosts in `net_allow`.
pub(crate) fn register(engine: &mut Engine, net_allow: &[String]) {
    let client = Rc::new(Client {
        agent: ureq::Agent::config_builder()
            .timeout_global(Some(TIMEOUT))
            .max_redirects(0)
            .https_only(true)
            .build()
            .into(),
        net_allow: net_allow.to_vec(),
    });
    let get = Rc::clone(&client);
    engine.register_fn("http_get", move |url: &str| get.get(url, &Map::new()));
    let get = Rc::clone(&client);
    engine.register_fn("http_get", move |url: &str, headers: Map| {
        get.get(url, &headers)
    });
    let post = Rc::clone(&client);
    engine.register_fn("http_post", move |url: &str, body: &str| {
        post.post(url, body, &Map::new())
    });
    let post = Rc::clone(&client);
    engine.register_fn("http_post", move |url: &str, body: &str, headers: Map| {
        post.post(url, body, &headers)
    });
    engine.register_fn("http_send", move |request: Map| client.send(&request));
}

/// The agent and the hosts one script may reach.
struct Client {
    agent: ureq::Agent,
    net_allow: Vec<String>,
}

impl Client {
    fn get(&self, url: &str, headers: &Map) -> ScriptResult {
        self.check(url)?;
        let mut request = self.agent.get(url);
        for (name, value) in headers {
            request = request.header(name.as_str(), value.to_string());
        }
        read(url, request.call())
    }

    fn post(&self, url: &str, body: &str, headers: &Map) -> ScriptResult {
        self.check(url)?;
        let mut request = self.agent.post(url);
        for (name, value) in headers {
            request = request.header(name.as_str(), value.to_string());
        }
        read(url, request.send(body))
    }

    /// Sends `request`: a POST when it has a `form` (a map) or a `body`, else a GET.
    fn send(&self, request: &Map) -> Result<Map, Box<EvalAltResult>> {
        let text = |name: &str| request.get(name).map(ToString::to_string);
        let map = |name: &str| {
            (request.get(name)).and_then(|value| value.read_lock::<Map>().map(|map| map.clone()))
        };
        let url = text("url").unwrap_or_default();
        self.check(&url)?;
        let mut builder = ureq::http::Request::builder().uri(&url);
        for (name, value) in map("headers").unwrap_or_default() {
            builder = builder.header(name.as_str(), value.to_string());
        }
        let body = match map("form") {
            Some(form) => {
                builder = builder.header("Content-Type", "application/x-www-form-urlencoded");
                Some(encode_form(&form))
            }
            None => text("body"),
        };
        let method = if body.is_some() { "POST" } else { "GET" };
        let request = (builder.method(method).body(body.unwrap_or_default()))
            .map_err(|_| format!("http: {}: a header is not valid", host(&url)))?;
        let request = (self.agent.configure_request(request))
            .http_status_as_error(false)
            .build();
        let mut response = (self.agent.run(request)).map_err(|e| failure(&url, &e))?;
        let status = i64::from(response.status().as_u16());
        let body = (response.body_mut().with_config().limit(MAX_BODY))
            .read_to_string()
            .map_err(|e| failure(&url, &e))?;
        Ok(Map::from([
            ("status".into(), Dynamic::from(status)),
            ("body".into(), Dynamic::from(body)),
        ]))
    }

    /// Refuses a URL that is not HTTPS or whose host is not in `net_allow`.
    fn check(&self, url: &str) -> Result<(), Box<EvalAltResult>> {
        let uri: Uri = url.parse().map_err(|_| "http: not a URL".to_owned())?;
        if uri.scheme_str() != Some("https") {
            return Err(format!("http: {}: only HTTPS is allowed", host(url)).into());
        }
        let host = uri.host().unwrap_or_default();
        if !self.net_allow.iter().any(|allowed| allowed == host) {
            return Err(format!("http: host {host} is not in net_allow").into());
        }
        Ok(())
    }
}

/// The body of a response, at most [`MAX_BODY`] bytes; a redirect is an error.
fn read(
    url: &str,
    response: Result<ureq::http::Response<ureq::Body>, ureq::Error>,
) -> ScriptResult {
    let error = |error: ureq::Error| failure(url, &error);
    let mut response = response.map_err(error)?;
    if response.status().is_redirection() {
        return Err(format!("http: {}: redirects are not followed", host(url)).into());
    }
    let text = response
        .body_mut()
        .with_config()
        .limit(MAX_BODY)
        .read_to_string()
        .map_err(error)?;
    Ok(text)
}

/// What went wrong, with no more of `url` than its host.
fn failure(url: &str, error: &ureq::Error) -> String {
    match error {
        ureq::Error::BadUri(_) => "http: not a URL".to_owned(),
        error => format!("http: {}: {error}", host(url)),
    }
}

fn host(url: &str) -> String {
    (url.parse::<Uri>().ok())
        .and_then(|uri| uri.host().map(str::to_owned))
        .unwrap_or_default()
}

/// `form` as `name=value&…`, percent-encoded.
fn encode_form(form: &Map) -> String {
    let pairs = (form.iter())
        .map(|(name, value)| format!("{}={}", encode(name), encode(&value.to_string())));
    pairs.collect::<Vec<_>>().join("&")
}

fn encode(text: &str) -> String {
    let mut encoded = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) {
            encoded.push(char::from(byte));
        } else {
            let _ = write!(encoded, "%{byte:02X}");
        }
    }
    encoded
}
