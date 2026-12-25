// SPDX-License-Identifier: GPL-3.0-only
//! Downloads and licence requests over HTTP. An error names only the host: a URL can hold a
//! token.

use std::thread;
use std::time::Duration;

use ureq::http::StatusCode;

use crate::WidevineError;
use crate::dash::ByteRange;
use crate::wrap::LicenceServer;

/// Longest time of one request.
const TIMEOUT: Duration = Duration::from_secs(20);

/// The largest manifest or licence answer: 4 MiB.
const MAX_TEXT: u64 = 4 << 20;

/// The largest part of a file: 64 MiB.
const MAX_RANGE: u64 = 64 << 20;

/// How often a part of a file is asked for before giving up, and the pause in between.
const TRIES: u32 = 3;
const PAUSE: Duration = Duration::from_millis(500);

/// The HTTP client; it keeps connections open between requests.
#[derive(Debug, Clone)]
pub struct Fetcher {
    agent: ureq::Agent,
}

impl Default for Fetcher {
    fn default() -> Self {
        let agent = ureq::Agent::config_builder()
            .timeout_global(Some(TIMEOUT))
            .build();
        Self {
            agent: agent.into(),
        }
    }
}

impl Fetcher {
    /// The text at `url`.
    ///
    /// # Errors
    ///
    /// [`WidevineError::Http`] when the request fails or the text is too long.
    pub fn text(&self, url: &str) -> Result<String, WidevineError> {
        let mut response = self.agent.get(url).call().map_err(|e| http(url, &e))?;
        (response.body_mut().with_config().limit(MAX_TEXT))
            .read_to_string()
            .map_err(|e| http(url, &e))
    }

    /// The bytes `range` of the file at `url`, asked for up to three times.
    ///
    /// # Errors
    ///
    /// [`WidevineError::Http`] when every try fails.
    pub fn range(&self, url: &str, range: ByteRange) -> Result<Vec<u8>, WidevineError> {
        let mut tries = 1;
        loop {
            match self.range_once(url, range) {
                Err(_) if tries < TRIES => {
                    tries += 1;
                    thread::sleep(PAUSE);
                }
                result => return result,
            }
        }
    }

    /// The whole file at `url`, asked for up to three times.
    ///
    /// # Errors
    ///
    /// [`WidevineError::Http`] when every try fails.
    pub fn whole(&self, url: &str) -> Result<Vec<u8>, WidevineError> {
        let mut tries = 1;
        loop {
            let result = (self.agent.get(url).call())
                .and_then(|mut r| r.body_mut().with_config().limit(MAX_RANGE).read_to_vec());
            match result {
                Err(_) if tries < TRIES => {
                    tries += 1;
                    thread::sleep(PAUSE);
                }
                result => return result.map_err(|e| http(url, &e)),
            }
        }
    }

    fn range_once(&self, url: &str, range: ByteRange) -> Result<Vec<u8>, WidevineError> {
        let request =
            (self.agent.get(url)).header("Range", format!("bytes={}-{}", range.0, range.1));
        let mut response = request.call().map_err(|e| http(url, &e))?;
        if response.status() != StatusCode::PARTIAL_CONTENT {
            return Err(failure(url, "the server does not send parts of files"));
        }
        let bytes = (response.body_mut().with_config().limit(MAX_RANGE))
            .read_to_vec()
            .map_err(|e| http(url, &e))?;
        if bytes.len() as u64 != range.1 - range.0 + 1 {
            return Err(failure(url, "a part of a file is incomplete"));
        }
        Ok(bytes)
    }

    /// The licence server's answer to `message`.
    ///
    /// # Errors
    ///
    /// [`WidevineError::Http`] when the request fails.
    pub fn post(&self, server: &LicenceServer, message: &[u8]) -> Result<Vec<u8>, WidevineError> {
        let url = &server.url;
        let (body, kind) = server.request(message);
        let mut request = (self.agent.post(url)).header("Content-Type", kind);
        for (name, value) in &server.headers {
            request = request.header(name, value);
        }
        let mut response = request.send(&body[..]).map_err(|e| http(url, &e))?;
        let answer = (response.body_mut().with_config().limit(MAX_TEXT))
            .read_to_vec()
            .map_err(|e| http(url, &e))?;
        server.licence(answer)
    }
}

fn http(url: &str, error: &ureq::Error) -> WidevineError {
    match error {
        ureq::Error::BadUri(_) => failure(url, "not a URL"),
        error => failure(url, &error.to_string()),
    }
}

fn failure(url: &str, message: &str) -> WidevineError {
    let host = (url.parse::<ureq::http::Uri>().ok())
        .and_then(|uri| uri.host().map(str::to_owned))
        .unwrap_or_default();
    WidevineError::Http {
        host,
        message: message.to_owned(),
    }
}
