// SPDX-License-Identifier: GPL-3.0-only
//! The guide feed: `guide.xml.gz` downloaded over HTTPS (Chat Master D-311).

use std::io::{BufReader, Read};
use std::time::Duration;

use flate2::read::MultiGzDecoder;

use crate::EpgError;
use crate::xmltv::{Programme, parse_guide};

/// The most of the compressed guide that is downloaded: 20 MiB.
const MAX_DOWNLOAD: u64 = 20 * 1024 * 1024;

/// The most of the guide that is read once uncompressed: 200 MiB.
const MAX_GUIDE: u64 = 200 * 1024 * 1024;

/// The programmes of `channels` in the gzip-compressed XMLTV guide `input`.
///
/// # Errors
///
/// [`EpgError::Xml`] when the guide cannot be uncompressed or read.
pub fn read_guide_gz(input: impl Read, channels: &[&str]) -> Result<Vec<Programme>, EpgError> {
    let guide = MultiGzDecoder::new(input).take(MAX_GUIDE);
    parse_guide(BufReader::new(guide), channels)
}

/// Downloads the gzip-compressed XMLTV guide at `url`, following redirects, and gives the
/// programmes of `channels`; the download gives up after `timeout` or past 20 MiB.
///
/// # Errors
///
/// [`EpgError::Http`] when the request fails, [`EpgError::Xml`] when the guide cannot be
/// read.
pub fn download_guide(
    url: &str,
    channels: &[&str],
    timeout: Duration,
) -> Result<Vec<Programme>, EpgError> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(timeout))
        .build()
        .into();
    let mut response = agent.get(url).call().map_err(|error| EpgError::Http {
        url: url.to_owned(),
        message: error.to_string(),
    })?;
    let body = response
        .body_mut()
        .with_config()
        .limit(MAX_DOWNLOAD)
        .reader();
    read_guide_gz(body, channels)
}
