// SPDX-License-Identifier: GPL-3.0-only
//! The media segments of a fragmented MP4: where they are in the file, and the encrypted
//! samples of each.

use std::ops::Range;

use super::{Mp4Box, Protection, boxes, free, mp4, number, offset, slice};
use crate::WidevineError;

/// One encrypted sample (a video frame or an audio packet) of a segment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sample {
    /// Its bytes in the segment.
    pub bytes: Range<usize>,
    /// Its IV, filled with zeros to 16 bytes.
    pub iv: [u8; 16],
    /// Its parts, each a number of clear bytes and then of encrypted ones; none when all of
    /// it is encrypted.
    pub parts: Vec<(u32, u32)>,
}

/// The byte ranges (first and last) of the segments that the index `sidx` lists; the index
/// ends at byte `end` of the file.
///
/// # Errors
///
/// [`WidevineError::Mp4`] when there is no index or it is damaged.
pub fn segment_ranges(sidx: &[u8], end: u64) -> Result<Vec<(u64, u64)>, WidevineError> {
    let index = (boxes(sidx, 0, sidx.len())?.into_iter())
        .find(|found| &found.kind == b"sidx")
        .ok_or_else(|| mp4("there is no segment index"))?;
    let (first, entries) = if number(sidx, index.body, 1)? == 0 {
        (number(sidx, index.body + 16, 4)?, index.body + 20)
    } else {
        (number(sidx, index.body + 20, 8)?, index.body + 28)
    };
    let count = offset(sidx, entries + 2, 2)?;
    let mut start = end.saturating_add(first);
    let mut ranges = Vec::with_capacity(count);
    for entry in 0..count {
        let size = number(sidx, entries + 4 + entry * 12, 4)?;
        if size == 0 || size >> 31 == 1 {
            return Err(mp4("the segment index is not a plain list"));
        }
        ranges.push((start, start.saturating_add(size - 1)));
        start = start.saturating_add(size);
    }
    Ok(ranges)
}

/// The encrypted samples of the segment `data`, whose encryption boxes become `free`; none
/// when the segment is clear.
///
/// # Errors
///
/// [`WidevineError::Mp4`] when the boxes are damaged or a sample is outside the segment.
pub fn encrypted_samples(
    data: &mut [u8],
    protection: &Protection,
) -> Result<Vec<Sample>, WidevineError> {
    let mut samples = Vec::new();
    for moof in boxes(data, 0, data.len())? {
        if &moof.kind != b"moof" {
            continue;
        }
        for traf in boxes(data, moof.body, moof.end)? {
            if &traf.kind == b"traf" {
                samples.extend(track_samples(data, moof.start, traf, protection)?);
            }
        }
    }
    Ok(samples)
}

/// The encrypted samples of the track fragment `traf` of the fragment at `base`.
fn track_samples(
    data: &mut [u8],
    base: usize,
    traf: Mp4Box,
    protection: &Protection,
) -> Result<Vec<Sample>, WidevineError> {
    let mut default_size = 0;
    let mut places = Vec::new();
    let mut encryption = None;
    for found in boxes(data, traf.body, traf.end)? {
        let content = slice(data, found.body, found.end - found.body)?;
        match &found.kind {
            b"tfhd" => default_size = default_sample_size(content)?,
            b"trun" => places.extend(sample_places(content, base, default_size)?),
            b"senc" => {
                encryption = Some(sample_encryption(content, protection)?);
                free(data, found);
            }
            b"saiz" | b"saio" | b"sgpd" | b"sbgp" => free(data, found),
            _ => {}
        }
    }
    let Some(encryption) = encryption else {
        return Ok(Vec::new());
    };
    if encryption.len() != places.len() {
        return Err(mp4("samples and their encryption do not match"));
    }
    if places.last().is_some_and(|last| last.end > data.len()) {
        return Err(mp4("a sample is outside its segment"));
    }
    Ok((places.into_iter().zip(encryption))
        .map(|(bytes, (iv, parts))| Sample { bytes, iv, parts })
        .collect())
}

/// The sample size that the content `data` of a track fragment header gives, or 0.
fn default_sample_size(data: &[u8]) -> Result<usize, WidevineError> {
    let flags = number(data, 0, 4)?;
    if flags & 1 != 0 {
        return Err(mp4("a fragment has an absolute position"));
    }
    let before = [2, 8].iter().filter(|flag| flags & **flag != 0).count();
    if flags & 16 == 0 {
        return Ok(0);
    }
    offset(data, 8 + 4 * before, 4)
}

/// Where the samples of the run with the content `data` are in the segment.
fn sample_places(
    data: &[u8],
    base: usize,
    default_size: usize,
) -> Result<Vec<Range<usize>>, WidevineError> {
    let flags = number(data, 0, 4)?;
    let count = offset(data, 4, 4)?;
    let has = |flag: u64| usize::from(flags & flag != 0);
    if has(1) == 0 {
        return Err(mp4("a run does not say where it starts"));
    }
    let mut start = base.saturating_add(offset(data, 8, 4)?);
    let first = 12 + 4 * has(4);
    let fields = 4 * (has(0x100) + has(0x200) + has(0x400) + has(0x800));
    let mut places = Vec::new();
    for sample in 0..count {
        let size = if has(0x200) == 1 {
            offset(data, first + sample * fields + 4 * has(0x100), 4)?
        } else {
            default_size
        };
        let end = start.saturating_add(size);
        if size == 0 {
            return Err(mp4("a sample has no size"));
        }
        places.push(start..end);
        start = end;
    }
    Ok(places)
}

/// A sample's IV and its clear and encrypted parts.
type Encryption = ([u8; 16], Vec<(u32, u32)>);

/// What the content `data` of a `senc` box says about each sample.
fn sample_encryption(
    data: &[u8],
    protection: &Protection,
) -> Result<Vec<Encryption>, WidevineError> {
    let has_parts = number(data, 0, 4)? & 2 != 0;
    let count = offset(data, 4, 4)?;
    let mut next = 8;
    let mut samples = Vec::new();
    for _ in 0..count {
        let own = slice(data, next, protection.iv_size)?;
        next += own.len();
        let mut iv = [0; 16];
        let used = if own.is_empty() {
            &protection.constant_iv
        } else {
            own
        };
        iv[..used.len()].copy_from_slice(used);
        let mut parts = Vec::new();
        if has_parts {
            for _ in 0..number(data, next, 2)? {
                parts.push((part(data, next + 2, 2)?, part(data, next + 4, 4)?));
                next += 6;
            }
            next += 2;
        }
        samples.push((iv, parts));
    }
    Ok(samples)
}

/// The number of `size` bytes at `at`, as a part's length.
fn part(data: &[u8], at: usize, size: usize) -> Result<u32, WidevineError> {
    u32::try_from(number(data, at, size)?).map_err(|_| mp4("a part is too long"))
}
