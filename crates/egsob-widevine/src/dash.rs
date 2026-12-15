// SPDX-License-Identifier: GPL-3.0-only
//! The streams of a DASH manifest that the box plays: H.264 video and AAC audio, each one
//! MP4 file with an index (`SegmentBase`).

use quick_xml::events::{BytesStart, Event};
use quick_xml::{Reader, XmlVersion};

use crate::WidevineError;

/// The tallest video chosen, in lines.
const MAX_HEIGHT: u64 = 1080;

/// The first and last byte of a part of a file.
pub type ByteRange = (u64, u64);

/// One stream: a file, and where its init segment and its index are.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MediaFile {
    /// The file's URL.
    pub url: String,
    /// The init segment.
    pub init: ByteRange,
    /// The index of the segments.
    pub index: ByteRange,
}

/// The video and the audio to play.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Streams {
    /// The best H.264 video of at most 1080 lines.
    pub video: MediaFile,
    /// The best AAC audio in the language that the manifest gives first.
    pub audio: MediaFile,
}

/// A representation as read so far.
#[derive(Debug, Clone, Default)]
struct Candidate {
    codecs: String,
    language: String,
    height: u64,
    bandwidth: u64,
    file: MediaFile,
}

/// Chooses the streams of the manifest `text`, which was read from `base`.
///
/// # Errors
///
/// [`WidevineError::Manifest`] when it is not well-formed or has no video or audio that the
/// box plays.
pub fn choose_streams(text: &str, base: &str) -> Result<Streams, WidevineError> {
    let candidates: Vec<Candidate> = (read(text, base)?.into_iter())
        .filter(|candidate| candidate.file.index.1 > 0 && candidate.file.init.1 > 0)
        .collect();
    let video = (candidates.iter())
        .filter(|found| found.codecs.starts_with("avc1") && found.height <= MAX_HEIGHT)
        .max_by_key(|found| (found.height, found.bandwidth));
    let mut sounds = (candidates.iter())
        .filter(|found| found.codecs.starts_with("mp4a"))
        .peekable();
    let language = sounds.peek().map(|found| found.language.clone());
    let audio = sounds
        .filter(|found| Some(&found.language) == language.as_ref())
        .max_by_key(|found| found.bandwidth);
    match (video, audio) {
        (Some(video), Some(audio)) => Ok(Streams {
            video: video.file.clone(),
            audio: audio.file.clone(),
        }),
        (None, _) => Err(manifest("no H.264 video that the box plays")),
        (_, None) => Err(manifest("no AAC audio that the box plays")),
    }
}

/// Every representation of the manifest, in order.
fn read(text: &str, base: &str) -> Result<Vec<Candidate>, WidevineError> {
    let mut reader = Reader::from_str(text);
    let mut found = Vec::new();
    let mut set = Candidate::default();
    let mut current: Option<Candidate> = None;
    let mut in_url = false;
    loop {
        let event = reader
            .read_event()
            .map_err(|error| manifest(&error.to_string()))?;
        match event {
            Event::Eof => return Ok(found),
            Event::Start(start) | Event::Empty(start) => match start.name().as_ref() {
                "AdaptationSet" => {
                    set = Candidate::default();
                    read_attributes(&start, &mut set)?;
                }
                "Representation" => {
                    let mut candidate = set.clone();
                    read_attributes(&start, &mut candidate)?;
                    current = Some(candidate);
                }
                "BaseURL" => in_url = true,
                "SegmentBase" | "Initialization" => {
                    if let Some(candidate) = &mut current {
                        read_attributes(&start, candidate)?;
                    }
                }
                _ => {}
            },
            Event::Text(url) if in_url => {
                if let Some(candidate) = &mut current {
                    candidate.file.url = join(base, url.xml10_content().trim());
                }
            }
            Event::End(end) => match end.name().as_ref() {
                "BaseURL" => in_url = false,
                "Representation" => found.extend(current.take()),
                _ => {}
            },
            _ => {}
        }
    }
}

/// Takes what the attributes of `start` say into `candidate`.
fn read_attributes(start: &BytesStart<'_>, candidate: &mut Candidate) -> Result<(), WidevineError> {
    for attribute in start.attributes().flatten() {
        let value = attribute
            .normalized_value(XmlVersion::Implicit1_0)
            .map_err(|error| manifest(&error.to_string()))?;
        match attribute.key.as_ref() {
            "codecs" => candidate.codecs = value.into_owned(),
            "lang" => candidate.language = value.into_owned(),
            "height" => candidate.height = value.parse().unwrap_or(0),
            "bandwidth" => candidate.bandwidth = value.parse().unwrap_or(0),
            "indexRange" => candidate.file.index = byte_range(&value)?,
            "range" => candidate.file.init = byte_range(&value)?,
            _ => {}
        }
    }
    Ok(())
}

/// The range written as `<first>-<last>`.
fn byte_range(text: &str) -> Result<ByteRange, WidevineError> {
    text.split_once('-')
        .and_then(|(first, last)| Some((first.parse().ok()?, last.parse().ok()?)))
        .filter(|(first, last)| first <= last)
        .ok_or_else(|| manifest(&format!("\"{text}\" is not a byte range")))
}

/// `url` as it is when absolute, else next to the manifest at `base`.
fn join(base: &str, url: &str) -> String {
    if url.contains("://") {
        return url.to_owned();
    }
    let base = base.split(['?', '#']).next().unwrap_or_default();
    let folder = base.rsplit_once('/').map_or(base, |(folder, _)| folder);
    format!("{folder}/{url}")
}

fn manifest(message: &str) -> WidevineError {
    WidevineError::Manifest(message.to_owned())
}
