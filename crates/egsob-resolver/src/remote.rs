// SPDX-License-Identifier: GPL-3.0-only
//! Reads one small file of a zip archive on a server, without downloading the archive (Chat
//! Master D-356).

use std::io::{self, Read, Seek, SeekFrom};
use std::time::Duration;

use ureq::http::StatusCode;

use crate::error::ResolverError;
use crate::fetch::{agent, http_error};

/// The most bytes read of the file, which is a text.
const MAX_TEXT: u64 = 64 * 1024;

/// The text file `entry` of the zip archive of `size` bytes at `url`. Each request may take
/// `timeout`.
///
/// # Errors
///
/// [`ResolverError::Http`] when the archive cannot be read, or has no such text.
pub fn fetch_entry(
    url: &str,
    size: u64,
    entry: &str,
    timeout: Duration,
) -> Result<String, ResolverError> {
    let remote = Remote {
        agent: agent(timeout),
        url,
        size,
        at: 0,
    };
    let mut zip = zip::ZipArchive::new(remote).map_err(|error| http_error(url, &error))?;
    let file = (zip.by_name(entry)).map_err(|error| http_error(url, &error))?;
    let mut text = String::new();
    (file.take(MAX_TEXT).read_to_string(&mut text)).map_err(|error| http_error(url, &error))?;
    Ok(text)
}

/// A file on a server, read in parts.
struct Remote<'a> {
    agent: ureq::Agent,
    url: &'a str,
    size: u64,
    at: u64,
}

impl Read for Remote<'_> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let end = self.size.min(self.at + buffer.len() as u64);
        if self.at >= end {
            return Ok(0);
        }
        let range = format!("bytes={}-{}", self.at, end - 1);
        // Google's server sends the whole file to a client that takes compressed answers.
        let request = (self.agent.get(self.url))
            .header("Range", range)
            .header("Accept-Encoding", "identity");
        let mut response = request.call().map_err(io::Error::other)?;
        if response.status() != StatusCode::PARTIAL_CONTENT {
            return Err(io::Error::other("the server does not send parts of files"));
        }
        let read = response.body_mut().as_reader().read(buffer)?;
        self.at += read as u64;
        Ok(read)
    }
}

impl Seek for Remote<'_> {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        let at = match to {
            SeekFrom::Start(at) => Some(at),
            SeekFrom::End(by) => self.size.checked_add_signed(by),
            SeekFrom::Current(by) => self.at.checked_add_signed(by),
        };
        self.at = at.ok_or_else(|| io::Error::from(io::ErrorKind::InvalidInput))?;
        Ok(self.at)
    }
}
