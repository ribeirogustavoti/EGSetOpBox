// SPDX-License-Identifier: GPL-3.0-only
//! The streams of a DASH manifest that the box plays: H.264 video and AAC audio, each one
//! MP4 file with an index (`SegmentBase`), or files numbered by a `SegmentTemplate`.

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
    /// The files of a stream cut into numbered segments, when it is.
    pub numbered: Option<Numbered>,
}

/// A stream cut into the files `init` and `media` with `$Number$` from `first`, `count` of
/// them (a `SegmentTemplate` without a `SegmentTimeline`, Chat Master D-476).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Numbered {
    /// The init segment's URL.
    pub init: String,
    /// The segments' URL, with `$Number$` in it.
    pub media: String,
    /// The first segment's number.
    pub first: u64,
    /// How many segments there are.
    pub count: u64,
}

/// A `SegmentTemplate` as written: `$RepresentationID$` is not replaced yet.
#[derive(Debug, Clone, Default)]
struct Template {
    init: String,
    media: String,
    first: u64,
    duration: u64,
    timescale: u64,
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
    id: String,
    template: Option<Template>,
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
        .filter(|found| {
            found.file.numbered.is_some() || (found.file.index.1 > 0 && found.file.init.1 > 0)
        })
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
    let mut reading = Reading {
        base,
        ..Reading::default()
    };
    loop {
        let event = reader
            .read_event()
            .map_err(|error| manifest(&error.to_string()))?;
        match event {
            Event::Eof => return Ok(reading.found),
            Event::Start(start) => reading.start(&start)?,
            Event::Empty(start) => {
                reading.start(&start)?;
                reading.end(start.name().as_ref());
            }
            Event::Text(url) if reading.in_url => {
                if let Some(candidate) = &mut reading.current {
                    candidate.file.url = join(base, url.xml10_content().trim());
                }
            }
            Event::End(end) => reading.end(end.name().as_ref()),
            _ => {}
        }
    }
}

/// What [`read`] has read so far.
#[derive(Default)]
struct Reading<'a> {
    base: &'a str,
    found: Vec<Candidate>,
    /// The adaptation set's attributes, which its representations start from.
    set: Candidate,
    current: Option<Candidate>,
    in_url: bool,
    /// How long the presentation lasts.
    millis: u64,
}

impl Reading<'_> {
    fn start(&mut self, start: &BytesStart<'_>) -> Result<(), WidevineError> {
        match start.name().as_ref() {
            "MPD" => self.millis = presentation_millis(start),
            "SegmentTemplate" => {
                let template = Some(read_template(start));
                match &mut self.current {
                    Some(candidate) => candidate.template = template,
                    None => self.set.template = template,
                }
            }
            "AdaptationSet" => {
                self.set = Candidate::default();
                read_attributes(start, &mut self.set)?;
            }
            "Representation" => {
                let mut candidate = self.set.clone();
                read_attributes(start, &mut candidate)?;
                self.current = Some(candidate);
            }
            "BaseURL" => self.in_url = true,
            "SegmentBase" | "Initialization" => {
                if let Some(candidate) = &mut self.current {
                    read_attributes(start, candidate)?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn end(&mut self, name: &str) {
        match name {
            "BaseURL" => self.in_url = false,
            "Representation" => {
                let done = self
                    .current
                    .take()
                    .map(|c| numbered(c, self.base, self.millis));
                self.found.extend(done);
            }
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
            "id" => candidate.id = value.into_owned(),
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

/// The attributes of a `SegmentTemplate`.
fn read_template(start: &BytesStart<'_>) -> Template {
    let mut template = Template {
        first: 1,
        timescale: 1,
        ..Template::default()
    };
    for (key, value) in attributes(start) {
        match key.as_str() {
            "initialization" => template.init = value,
            "media" => template.media = value,
            "startNumber" => template.first = value.parse().unwrap_or(1),
            "duration" => template.duration = value.parse().unwrap_or(0),
            "timescale" => template.timescale = value.parse().unwrap_or(1),
            _ => {}
        }
    }
    template
}

/// `candidate` with its numbered files, when its template names them by `$Number$` and the
/// presentation lasts `millis`.
fn numbered(mut candidate: Candidate, base: &str, millis: u64) -> Candidate {
    let Some(template) = candidate.template.take() else {
        return candidate;
    };
    let named = |text: &str| join(base, &text.replace("$RepresentationID$", &candidate.id));
    // Each segment lasts `duration / timescale` seconds.
    let length = template.duration.saturating_mul(1000);
    let total = millis.saturating_mul(template.timescale.max(1));
    if template.media.contains("$Number$") && length > 0 && total > 0 {
        candidate.file.numbered = Some(Numbered {
            init: named(&template.init),
            media: named(&template.media),
            first: template.first,
            count: total.div_ceil(length),
        });
    }
    candidate
}

/// How long the presentation lasts in milliseconds, from the `MPD`'s
/// `mediaPresentationDuration` (`PT1H2M55.275S`); 0 when it does not say.
fn presentation_millis(start: &BytesStart<'_>) -> u64 {
    let Some((_, text)) = attributes(start).find(|(key, _)| key == "mediaPresentationDuration")
    else {
        return 0;
    };
    let Some(time) = text.strip_prefix("PT") else {
        return 0;
    };
    let (mut millis, mut number) = (0, String::new());
    for c in time.chars() {
        let unit = match c {
            'H' => 3_600_000,
            'M' => 60_000,
            'S' => 1000,
            _ => {
                number.push(c);
                continue;
            }
        };
        millis += in_millis(&number, unit);
        number.clear();
    }
    millis
}

/// `number` (`55.275`) times `unit` milliseconds.
fn in_millis(number: &str, unit: u64) -> u64 {
    let (whole, fraction) = number.split_once('.').unwrap_or((number, ""));
    let fraction: String = fraction.chars().chain("000".chars()).take(3).collect();
    let whole: u64 = whole.parse().unwrap_or(0);
    let fraction: u64 = fraction.parse().unwrap_or(0);
    whole * unit + fraction * unit / 1000
}

/// The attributes of `start` that can be read, as names and values.
fn attributes<'a>(start: &'a BytesStart<'_>) -> impl Iterator<Item = (String, String)> + 'a {
    start.attributes().flatten().filter_map(|attribute| {
        let value = attribute.normalized_value(XmlVersion::Implicit1_0).ok()?;
        let key = attribute.key.as_ref().to_owned();
        Some((key, value.into_owned()))
    })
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
