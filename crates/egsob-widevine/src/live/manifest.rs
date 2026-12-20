// SPDX-License-Identifier: GPL-3.0-only
//! The manifest of a live DASH stream: its streams, their segments, and the ones that play.

use std::time::Duration;

use quick_xml::events::{BytesStart, Event};
use quick_xml::{Reader, XmlVersion};

use crate::WidevineError;

/// The tallest video chosen, in lines.
const MAX_HEIGHT: u64 = 1080;

/// One segment: when it starts and how long it is, in the timescale of its stream.
pub type Segment = (u64, u64);

/// One stream of the manifest.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Representation {
    /// Its id, which is in the names of its segments.
    pub id: String,
    /// The codecs, e.g. `avc1.64001F`.
    pub codecs: String,
    /// The language.
    pub language: String,
    /// The height in lines; 0 for audio.
    pub height: u64,
    /// The bits per second.
    pub bandwidth: u64,
    /// The units of time in a second.
    pub timescale: u64,
    /// Where its files are.
    pub folder: String,
    /// The template of its init segment.
    pub init: String,
    /// The template of its other segments.
    pub media: String,
    /// Its segments, oldest first.
    pub segments: Vec<Segment>,
}

impl Representation {
    /// The URL of the segment at `time`, or of the init segment, as `template` names it.
    #[must_use]
    pub fn url(&self, template: &str, time: u64) -> String {
        let name = template
            .replace("$RepresentationID$", &self.id)
            .replace("$Time$", &time.to_string());
        format!("{}{name}", self.folder)
    }

    /// `time` in microseconds.
    #[must_use]
    pub fn micros(&self, time: u64) -> u128 {
        u128::from(time) * 1_000_000 / u128::from(self.timescale.max(1))
    }

    /// How long a segment of the length `time` plays.
    pub(super) fn lasting(&self, time: u64) -> Duration {
        Duration::from_micros(u64::try_from(self.micros(time)).unwrap_or(u64::MAX))
    }
}

/// Whether the manifest `text` is of a live stream.
#[must_use]
pub fn is_live(text: &str) -> bool {
    text.contains("type=\"dynamic\"")
}

/// The streams of the live manifest `text`, which was read from `base`.
///
/// # Errors
///
/// [`WidevineError::Manifest`] when it is not well-formed.
pub fn representations(text: &str, base: &str) -> Result<Vec<Representation>, WidevineError> {
    let path = base.split(['?', '#']).next().unwrap_or_default();
    let mut folder = path.rsplit_once('/').map_or(path, |(to, _)| to).to_owned() + "/";
    let mut reader = Reader::from_str(text);
    let mut found = Vec::new();
    let mut set = Representation::default();
    let mut in_url = false;
    loop {
        let event = reader.read_event().map_err(|e| error(&e.to_string()))?;
        match event {
            Event::Eof => return Ok(found),
            Event::Start(start) | Event::Empty(start) => match start.name().as_ref() {
                "AdaptationSet" => {
                    set = Representation::default();
                    set.folder.clone_from(&folder);
                    read_attributes(&start, &mut set)?;
                }
                "SegmentTemplate" => read_attributes(&start, &mut set)?,
                "S" => add_segments(&start, &mut set.segments)?,
                "Representation" => {
                    let mut representation = set.clone();
                    read_attributes(&start, &mut representation)?;
                    found.push(representation);
                }
                "BaseURL" => in_url = true,
                _ => {}
            },
            Event::Text(url) if in_url => folder.push_str(url.xml10_content().trim()),
            Event::End(end) if end.name().as_ref() == "BaseURL" => in_url = false,
            _ => {}
        }
    }
}

fn read_attributes(start: &BytesStart<'_>, into: &mut Representation) -> Result<(), WidevineError> {
    for (key, value) in attributes(start)? {
        match key.as_str() {
            "id" => into.id = value,
            "codecs" => into.codecs = value,
            "lang" => into.language = value,
            "height" => into.height = value.parse().unwrap_or(0),
            "bandwidth" => into.bandwidth = value.parse().unwrap_or(0),
            "timescale" => into.timescale = value.parse().unwrap_or(1),
            "initialization" => into.init = value,
            "media" => into.media = value,
            _ => {}
        }
    }
    Ok(())
}

/// Adds what an `S` element says: a first segment and how often it is repeated.
fn add_segments(start: &BytesStart<'_>, into: &mut Vec<Segment>) -> Result<(), WidevineError> {
    let mut time = into.last().map_or(0, |(time, length)| time + length);
    let (mut length, mut repeats) = (0, 0_u64);
    for (key, value) in attributes(start)? {
        match key.as_str() {
            "t" => time = value.parse().unwrap_or(time),
            "d" => length = value.parse().unwrap_or(0),
            "r" => repeats = value.parse().unwrap_or(0),
            _ => {}
        }
    }
    if length == 0 || repeats > 100_000 {
        return Err(error("the timeline makes no sense"));
    }
    into.extend((0..=repeats).map(|n| (time + n * length, length)));
    Ok(())
}

fn attributes(start: &BytesStart<'_>) -> Result<Vec<(String, String)>, WidevineError> {
    (start.attributes().flatten())
        .map(|attribute| {
            let value = attribute
                .normalized_value(XmlVersion::Implicit1_0)
                .map_err(|e| error(&e.to_string()))?;
            Ok((attribute.key.as_ref().to_owned(), value.into_owned()))
        })
        .collect()
}

/// The best video that the box plays, and the best audio in the first language.
///
/// # Errors
///
/// [`WidevineError::Manifest`] when there is no such video or audio.
pub fn choose(found: &[Representation]) -> Result<[&Representation; 2], WidevineError> {
    let usable = |kind: &'static str| {
        (found.iter()).filter(move |one| one.codecs.starts_with(kind) && !one.segments.is_empty())
    };
    let video = usable("avc1")
        .filter(|one| one.height <= MAX_HEIGHT)
        .max_by_key(|one| (one.height, one.bandwidth))
        .ok_or_else(|| error("no H.264 video that the box plays"))?;
    let language = usable("mp4a").next().map(|one| &one.language);
    let audio = usable("mp4a")
        .filter(|one| Some(&one.language) == language)
        .max_by_key(|one| one.bandwidth)
        .ok_or_else(|| error("no AAC audio that the box plays"))?;
    Ok([video, audio])
}

pub(super) fn error(message: &str) -> WidevineError {
    WidevineError::Manifest(message.to_owned())
}
