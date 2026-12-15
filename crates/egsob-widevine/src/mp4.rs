// SPDX-License-Identifier: GPL-3.0-only
//! Fragmented MP4 with common encryption: the start of a file (its init segment) is
//! rewritten as clear video or audio, and says how the samples are encrypted.

use crate::WidevineError;

pub mod segment;

/// Widevine's id in a `pssh` box.
const WIDEVINE_ID: [u8; 16] = [
    0xed, 0xef, 0x8b, 0xa9, 0x79, 0xd6, 0x4a, 0xce, 0xa3, 0xc8, 0x27, 0xdc, 0xd5, 0x1d, 0x21, 0xed,
];

/// One box: its type, where it and its content start, and where it ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mp4Box {
    /// The type, e.g. `moov`.
    pub kind: [u8; 4],
    /// Where the box starts.
    pub start: usize,
    /// Where its content starts.
    pub body: usize,
    /// Where it ends.
    pub end: usize,
}

/// How a file's samples are encrypted.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Protection {
    /// The scheme: `cenc` or `cbcs`.
    pub scheme: String,
    /// The id of the key.
    pub key_id: [u8; 16],
    /// Bytes of each sample's own IV; 0 when all use `constant_iv`.
    pub iv_size: usize,
    /// The IV of every sample when `iv_size` is 0.
    pub constant_iv: Vec<u8>,
    /// Encrypted and clear 16-byte blocks that alternate (`cbcs`); 0 and 0 without a pattern.
    pub pattern: (u32, u32),
    /// Widevine's `pssh` box, which a licence request starts from.
    pub pssh: Option<Vec<u8>>,
}

/// The big-endian number of `size` bytes (at most 8) at `at`.
///
/// # Errors
///
/// [`WidevineError::Mp4`] when `data` ends before it.
pub fn number(data: &[u8], at: usize, size: usize) -> Result<u64, WidevineError> {
    let bytes = slice(data, at, size)?;
    Ok(bytes
        .iter()
        .fold(0, |value, byte| value << 8 | u64::from(*byte)))
}

/// Like [`number`], as a size or an offset.
///
/// # Errors
///
/// As [`number`], or when it does not fit.
pub fn offset(data: &[u8], at: usize, size: usize) -> Result<usize, WidevineError> {
    usize::try_from(number(data, at, size)?).map_err(|_| mp4("a size is too large"))
}

/// The `size` bytes at `at`.
///
/// # Errors
///
/// [`WidevineError::Mp4`] when `data` ends before them.
pub fn slice(data: &[u8], at: usize, size: usize) -> Result<&[u8], WidevineError> {
    at.checked_add(size)
        .and_then(|end| data.get(at..end))
        .ok_or_else(|| mp4("the data ends too early"))
}

/// The boxes in `data[from..to]`, in order.
///
/// # Errors
///
/// [`WidevineError::Mp4`] when a box does not fit in its place.
pub fn boxes(data: &[u8], from: usize, to: usize) -> Result<Vec<Mp4Box>, WidevineError> {
    let mut found = Vec::new();
    let mut start = from;
    while start < to {
        let (size, header) = match offset(data, start, 4)? {
            0 => (to - start, 8),
            1 => (offset(data, start + 8, 8)?, 16),
            size => (size, 8),
        };
        let end = start.checked_add(size).filter(|end| *end <= to);
        let Some(end) = end.filter(|_| size >= header) else {
            return Err(mp4("a box does not fit"));
        };
        found.push(Mp4Box {
            kind: array(data, start + 4)?,
            start,
            body: start + header,
            end,
        });
        start = end;
    }
    Ok(found)
}

/// Renames the box `found` to `free`, so a player skips it.
pub fn free(data: &mut [u8], found: Mp4Box) {
    rename(data, found, *b"free");
}

/// Rewrites the init segment `data` as clear and returns how its samples are encrypted.
///
/// # Errors
///
/// [`WidevineError::Mp4`] when the boxes are damaged.
pub fn clear_init(data: &mut [u8]) -> Result<Protection, WidevineError> {
    let mut protection = Protection::default();
    walk(data, 0, data.len(), &mut protection)?;
    Ok(protection)
}

/// Goes through the boxes in `data[from..to]` and those inside them.
fn walk(
    data: &mut [u8],
    from: usize,
    to: usize,
    protection: &mut Protection,
) -> Result<(), WidevineError> {
    for found in boxes(data, from, to)? {
        match &found.kind {
            b"moov" | b"trak" | b"mdia" | b"minf" | b"stbl" => {
                walk(data, found.body, found.end, protection)?;
            }
            b"stsd" => {
                for entry in boxes(data, found.body + 8, found.end)? {
                    clear_entry(data, entry, protection)?;
                }
            }
            b"pssh" => {
                if slice(data, found.body + 4, 16)? == WIDEVINE_ID {
                    protection.pssh = Some(data[found.start..found.end].to_vec());
                }
                free(data, found);
            }
            _ => {}
        }
    }
    Ok(())
}

/// Gives the encrypted sample entry `entry` its clear type back; others stay as they are.
fn clear_entry(
    data: &mut [u8],
    entry: Mp4Box,
    protection: &mut Protection,
) -> Result<(), WidevineError> {
    let fields = match &entry.kind {
        b"encv" => 78,
        b"enca" => 28,
        _ => return Ok(()),
    };
    for found in boxes(data, entry.body + fields, entry.end)? {
        if &found.kind == b"sinf" {
            let kind = read_sinf(data, found, protection)?;
            rename(data, entry, kind);
            free(data, found);
        }
    }
    Ok(())
}

/// Reads the protection box `sinf`; returns the clear type of its sample entry.
fn read_sinf(
    data: &[u8],
    sinf: Mp4Box,
    protection: &mut Protection,
) -> Result<[u8; 4], WidevineError> {
    let mut kind = None;
    for found in boxes(data, sinf.body, sinf.end)? {
        match &found.kind {
            b"frma" => kind = Some(array(data, found.body)?),
            b"schm" => {
                let scheme = slice(data, found.body + 4, 4)?;
                protection.scheme = String::from_utf8_lossy(scheme).into_owned();
            }
            b"schi" => {
                for inner in boxes(data, found.body, found.end)? {
                    if &inner.kind == b"tenc" {
                        read_tenc(data, inner.body, protection)?;
                    }
                }
            }
            _ => {}
        }
    }
    kind.ok_or_else(|| mp4("an encrypted entry has no clear type"))
}

/// Reads the track's encryption defaults, a `tenc` box whose content is at `at`.
fn read_tenc(data: &[u8], at: usize, protection: &mut Protection) -> Result<(), WidevineError> {
    if number(data, at, 1)? > 0 {
        let pattern = slice(data, at + 5, 1)?[0];
        protection.pattern = (u32::from(pattern >> 4), u32::from(pattern & 15));
    }
    protection.iv_size = offset(data, at + 7, 1)?;
    protection.key_id = array(data, at + 8)?;
    if protection.iv_size == 0 {
        let size = offset(data, at + 24, 1)?;
        protection.constant_iv = slice(data, at + 25, size)?.to_vec();
    }
    if protection.iv_size > 16 || protection.constant_iv.len() > 16 {
        return Err(mp4("an IV is too long"));
    }
    Ok(())
}

/// The `N` bytes at `at`.
fn array<const N: usize>(data: &[u8], at: usize) -> Result<[u8; N], WidevineError> {
    let bytes = slice(data, at, N)?;
    bytes.try_into().map_err(|_| mp4("the data ends too early"))
}

/// Gives the box `found` the type `kind`.
fn rename(data: &mut [u8], found: Mp4Box, kind: [u8; 4]) {
    data[found.start + 4..found.start + 8].copy_from_slice(&kind);
}

pub(crate) fn mp4(message: &str) -> WidevineError {
    WidevineError::Mp4(message.to_owned())
}
