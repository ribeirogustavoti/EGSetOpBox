// SPDX-License-Identifier: GPL-3.0-only
//! The scripts' HTTP functions (Chat Master D-46, D-287): `http_get(url[, headers])` and
//! `http_post(url, body[, headers])` return the response body as a string. Only HTTPS to
//! the hosts in the add-on's `net_allow`, without redirects, within 10 s and 2 MiB.

use std::rc::Rc;
use std::time::Duration;

use rhai::{Engine, EvalAltResult, Map};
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
    engine.register_fn("http_post", move |url: &str, body: &str, headers: Map| {
        client.post(url, body, &headers)
    });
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

    /// Refuses a URL that is not HTTPS or whose host is not in `net_allow`.
    fn check(&self, url: &str) -> Result<(), Box<EvalAltResult>> {
        let uri: Uri = url
            .parse()
            .map_err(|_| format!("http: \"{url}\" is not a URL"))?;
        if uri.scheme_str() != Some("https") {
            return Err(format!("http: {url}: only HTTPS is allowed").into());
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
    let error = |error: ureq::Error| format!("http: {url}: {error}");
    let mut response = response.map_err(error)?;
    if response.status().is_redirection() {
        return Err(format!("http: {url}: redirects are not followed").into());
    }
    let text = response
        .body_mut()
        .with_config()
        .limit(MAX_BODY)
        .read_to_string()
        .map_err(error)?;
    Ok(text)
}
