// SPDX-License-Identifier: GPL-3.0-only
//! XMLTV guides (Chat Master D-311): the programmes of the wanted channels, with their times
//! in Unix seconds (UTC).

use std::io::BufRead;

use quick_xml::escape::resolve_predefined_entity;
use quick_xml::events::{BytesRef, BytesStart, Event};
use quick_xml::{Reader, XmlVersion};

use crate::EpgError;

/// One programme of a channel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Programme {
    /// The channel's XMLTV id, e.g. `JovemPanNews.br@SD`.
    pub channel: String,
    /// When it starts, in Unix seconds.
    pub start: i64,
    /// When it ends, in Unix seconds.
    pub stop: i64,
    /// Its first title.
    pub title: String,
    /// Its first description, if any.
    pub description: Option<String>,
}

/// The element whose text is being read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Field {
    Title,
    Description,
}

/// A programme being read, and the field whose text comes next.
struct Partial {
    programme: Programme,
    field: Option<Field>,
    has_description: bool,
}

/// The programmes in the XMLTV `input` of the channels whose ids are in `channels`, in the
/// guide's order. A programme without a title, or whose start or stop cannot be read, is
/// left out.
///
/// # Errors
///
/// [`EpgError::Xml`] when the guide is not well-formed.
pub fn parse_guide(input: impl BufRead, channels: &[&str]) -> Result<Vec<Programme>, EpgError> {
    let mut reader = Reader::from_reader(input);
    let mut buffer = Vec::new();
    let mut programmes = Vec::new();
    let mut partial: Option<Partial> = None;
    loop {
        let event = reader
            .read_event_into(&mut buffer)
            .map_err(|error| EpgError::Xml(error.to_string()))?;
        match event {
            Event::Eof => return Ok(programmes),
            Event::Start(start) if start.name().as_ref() == "programme" => {
                partial = begin(&start, channels);
            }
            Event::Start(start) => {
                if let Some(partial) = &mut partial {
                    partial.open(start.name().as_ref());
                }
            }
            Event::End(end) if end.name().as_ref() == "programme" => {
                programmes.extend(partial.take().and_then(Partial::finish));
            }
            Event::End(_) => {
                if let Some(partial) = &mut partial {
                    partial.field = None;
                }
            }
            Event::Text(text) => push(&mut partial, &text.xml10_content()),
            Event::CData(data) => push(&mut partial, &data.xml10_content()),
            Event::GeneralRef(reference) => push(&mut partial, &entity(&reference)),
            _ => {}
        }
        buffer.clear();
    }
}

/// An XMLTV time, `YYYYMMDDhhmmss` with an optional `+hhmm` or `-hhmm` offset (UTC when it
/// has none), in Unix seconds; `None` when it cannot be read.
#[must_use]
pub fn parse_time(text: &str) -> Option<i64> {
    let mut parts = text.split_whitespace();
    let [year, month, day, hour, minute, second] = fields(parts.next()?)?;
    let offset = match parts.next() {
        Some(offset) => offset_seconds(offset)?,
        None => 0,
    };
    let days = days_from_civil(year, month, day);
    Some(days * 86_400 + hour * 3_600 + minute * 60 + second - offset)
}

/// Year, month, day, hour, minute and second of `YYYYMMDDhhmmss`, when they are valid.
fn fields(digits: &str) -> Option<[i64; 6]> {
    if digits.len() != 14 || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let field = |range: std::ops::Range<usize>| digits[range].parse::<i64>().ok();
    let fields = [
        field(0..4)?,
        field(4..6)?,
        field(6..8)?,
        field(8..10)?,
        field(10..12)?,
        field(12..14)?,
    ];
    let [_, month, day, hour, minute, second] = fields;
    let valid = (1..=12).contains(&month)
        && (1..=31).contains(&day)
        && hour < 24
        && minute < 60
        && second < 61;
    valid.then_some(fields)
}

/// A new programme for `start` when its channel is wanted and its times can be read.
fn begin(start: &BytesStart<'_>, channels: &[&str]) -> Option<Partial> {
    let mut channel = None;
    let mut times = (None, None);
    for attribute in start.attributes().flatten() {
        let value = attribute.normalized_value(XmlVersion::Implicit1_0).ok()?;
        match attribute.key.as_ref() {
            "channel" => channel = Some(value.into_owned()),
            "start" => times.0 = parse_time(&value),
            "stop" => times.1 = parse_time(&value),
            _ => {}
        }
    }
    let channel = channel.filter(|channel| channels.contains(&channel.as_str()))?;
    Some(Partial {
        programme: Programme {
            channel,
            start: times.0?,
            stop: times.1?,
            title: String::new(),
            description: None,
        },
        field: None,
        has_description: false,
    })
}

impl Partial {
    /// Starts reading the first `title` or the first `desc`; other elements are skipped.
    fn open(&mut self, name: &str) {
        self.field = match name {
            "title" if self.programme.title.is_empty() => Some(Field::Title),
            "desc" if !self.has_description => {
                self.has_description = true;
                self.programme.description = Some(String::new());
                Some(Field::Description)
            }
            _ => None,
        };
    }

    /// The programme, with its texts trimmed; `None` without a title.
    fn finish(self) -> Option<Programme> {
        let title = self.programme.title.trim().to_owned();
        let description = (self.programme.description.as_deref())
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .map(str::to_owned);
        if title.is_empty() {
            return None;
        }
        Some(Programme {
            title,
            description,
            ..self.programme
        })
    }
}

/// Adds `text` to the field being read, if any.
fn push(partial: &mut Option<Partial>, text: &str) {
    let Some(partial) = partial else {
        return;
    };
    match partial.field {
        Some(Field::Title) => partial.programme.title.push_str(text),
        Some(Field::Description) => {
            if let Some(description) = &mut partial.programme.description {
                description.push_str(text);
            }
        }
        None => {}
    }
}

/// The text of an entity or character reference; an unknown one stays as written.
fn entity(reference: &BytesRef<'_>) -> String {
    if let Ok(Some(character)) = reference.resolve_char_ref() {
        return character.to_string();
    }
    let name = reference.xml10_content();
    resolve_predefined_entity(&name).map_or_else(|| format!("&{name};"), str::to_owned)
}

/// `+hhmm` or `-hhmm` in seconds.
fn offset_seconds(text: &str) -> Option<i64> {
    let (sign, digits) = match text.as_bytes().first()? {
        b'+' => (1, &text[1..]),
        b'-' => (-1, &text[1..]),
        _ => return None,
    };
    if digits.len() != 4 || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let hours: i64 = digits[..2].parse().ok()?;
    let minutes: i64 = digits[2..].parse().ok()?;
    Some(sign * (hours * 3_600 + minutes * 60))
}

/// Days since 1970-01-01 of a date in the proleptic Gregorian calendar.
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400;
    let shifted_month = (month + 9) % 12;
    let day_of_year = (153 * shifted_month + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}
