// SPDX-License-Identifier: GPL-3.0-only
//! One protected file played as clear MP4: downloaded and decrypted segment by segment while
//! the player reads it. Nothing is written to disk.

use std::io::Write;

use crate::WidevineError;
use crate::dash::{ByteRange, MediaFile, Numbered};
use crate::fetch::Fetcher;
use crate::module::{Decryption, Module};
use crate::mp4::segment::{encrypted_samples, segment_ranges};
use crate::mp4::{Protection, clear_init};

/// The largest video frame left out when the module says that it has no key for it, which
/// it does for small frames also when the key is usable (Chat Master D-354).
const MAX_LEFT_OUT: usize = 512;

/// A video or audio file that is ready to be played.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Track {
    url: String,
    video: bool,
    init: Vec<u8>,
    protection: Protection,
    segments: Segments,
}

/// Where the segments are: parts of the file, or numbered files (Chat Master D-476).
#[derive(Debug, Clone, PartialEq, Eq)]
enum Segments {
    Ranges(Vec<ByteRange>),
    Numbered(Numbered),
}

impl Track {
    /// Reads the start and the index of `file`, or the init segment of its numbered files.
    ///
    /// # Errors
    ///
    /// [`WidevineError::Http`] when they cannot be downloaded, [`WidevineError::Mp4`] when
    /// they are damaged or not encrypted for Widevine.
    pub fn open(fetcher: &Fetcher, file: &MediaFile, video: bool) -> Result<Self, WidevineError> {
        if let Some(numbered) = &file.numbered {
            let mut init = fetcher.whole(&numbered.init)?;
            let protection = clear_init(&mut init)?;
            return Ok(Self {
                url: numbered.media.clone(),
                video,
                init,
                protection,
                segments: Segments::Numbered(numbered.clone()),
            });
        }
        let mut init = fetcher.range(&file.url, file.init)?;
        let protection = clear_init(&mut init)?;
        let index = fetcher.range(&file.url, file.index)?;
        Ok(Self {
            url: file.url.clone(),
            video,
            init,
            protection,
            segments: Segments::Ranges(segment_ranges(&index, file.index.1 + 1)?),
        })
    }

    /// Whether the file is not encrypted: some services mark a clear title as protected
    /// (Chat Master D-476).
    #[must_use]
    pub fn is_clear(&self) -> bool {
        self.protection.scheme.is_empty()
    }

    /// Widevine's box, which a licence request starts from.
    ///
    /// # Errors
    ///
    /// [`WidevineError::Mp4`] when the file has none.
    pub fn pssh(&self) -> Result<&[u8], WidevineError> {
        (self.protection.pssh.as_deref())
            .ok_or_else(|| crate::mp4::mp4("the file is not encrypted for Widevine"))
    }

    /// Writes the whole file to `out`, clear.
    ///
    /// # Errors
    ///
    /// [`WidevineError::Io`] when `out` is closed, or what a download or the module
    /// reports.
    pub fn write(
        &self,
        fetcher: &Fetcher,
        module: &Module,
        out: &mut dyn Write,
    ) -> Result<(), WidevineError> {
        out.write_all(&self.init)?;
        let clear = self.is_clear();
        let mut write = |mut segment: Vec<u8>| -> Result<(), WidevineError> {
            if !clear {
                decrypt(module, &self.protection, self.video, &mut segment)?;
            }
            Ok(out.write_all(&segment)?)
        };
        match &self.segments {
            Segments::Ranges(ranges) => {
                for range in ranges {
                    write(fetcher.range(&self.url, *range)?)?;
                }
            }
            Segments::Numbered(numbered) => {
                for number in numbered.first..numbered.first + numbered.count {
                    let url = numbered.media.replace("$Number$", &number.to_string());
                    write(fetcher.whole(&url)?)?;
                }
            }
        }
        Ok(())
    }
}

/// Makes `segment`, of a `video` or of audio, clear in place.
pub(crate) fn decrypt(
    module: &Module,
    protection: &Protection,
    video: bool,
    segment: &mut [u8],
) -> Result<(), WidevineError> {
    for sample in encrypted_samples(segment, protection)? {
        if module.decrypt(segment, &sample, protection)? == Decryption::Done {
            continue;
        }
        let frame = &mut segment[sample.bytes];
        if !video || frame.len() > MAX_LEFT_OUT {
            let size = frame.len();
            let reason = format!("a key is missing for {size} bytes (video: {video})");
            return Err(WidevineError::Licence(reason));
        }
        leave_out(frame);
    }
    Ok(())
}

/// Turns an H.264 frame into filler data of the same size, which a decoder skips.
fn leave_out(frame: &mut [u8]) {
    tracing::info!("Widevine: left out a frame of {} bytes", frame.len());
    let Some(size) = frame
        .len()
        .checked_sub(4)
        .and_then(|n| u32::try_from(n).ok())
    else {
        return;
    };
    frame.fill(0xff);
    frame[..4].copy_from_slice(&size.to_be_bytes());
    if let [kind, .., last] = &mut frame[4..] {
        *kind = 12;
        *last = 0x80;
    }
}

#[cfg(test)]
mod tests;
