// SPDX-License-Identifier: GPL-3.0-only
//! A channel's row on Live TV: its fields, its initials and its colour.

use chrono::{Local, TimeZone};
use egsob_core::{Channel, OnAir, Programme, TestSource};

use super::{HUES, channel_row, hue, initials, message_row};

/// When the programme now on starts, in Unix seconds.
const START: i64 = 1_797_224_400;

fn channel(name: &str) -> Channel {
    Channel {
        number: 2,
        name: name.to_owned(),
        group: "News".to_owned(),
        favourite: false,
        addon: "jovempan.news".to_owned(),
        source: TestSource::YouTube("@jovempannews".to_owned()),
    }
}

/// A programme of one hour that starts at `start`.
fn programme(title: &str, start: i64) -> Programme {
    Programme {
        start,
        stop: start + 3_600,
        title: title.to_owned(),
        description: None,
    }
}

#[test]
fn a_row_has_the_programme_now_on_and_the_next_one() {
    let on_air = OnAir {
        now: Some(programme("Morning", START)),
        next: Some(programme("Weather", START + 3_600)),
    };
    let mut channel = channel("Jovem Pan News");
    let row = channel_row(&channel, &on_air, START + 900);
    assert_eq!(row.number, "2");
    assert_eq!(row.name, "Jovem Pan News");
    assert_eq!(row.initials, "JP");
    assert_eq!(row.hue, hue("Jovem Pan News"));
    assert!(!row.favourite);
    assert_eq!(row.programmes, "Morning  ·  next: Weather");
    let end = Local.timestamp_opt(START + 3_600, 0).unwrap();
    assert_eq!(row.until.as_str(), format!("until {}", end.format("%H:%M")));
    assert!((row.progress - 0.25).abs() < 1e-6);
    channel.favourite = true;
    let favourite = channel_row(&channel, &on_air, START + 900);
    assert!(favourite.favourite);
    assert_eq!(favourite.name, "Jovem Pan News");
}

#[test]
fn a_row_with_only_a_next_programme_has_no_end_and_no_progress() {
    let on_air = OnAir {
        now: None,
        next: Some(programme("Weather", START)),
    };
    let row = channel_row(&channel("One"), &on_air, START - 60);
    assert_eq!(row.programmes, "next: Weather");
    assert_eq!(row.until, "");
    assert!(row.progress.abs() < 1e-6);
}

#[test]
fn a_row_without_a_guide_has_its_name_alone() {
    let row = channel_row(&channel("One"), &OnAir::default(), START);
    assert_eq!((row.number.as_str(), row.name.as_str()), ("2", "One"));
    assert_eq!((row.programmes.as_str(), row.until.as_str()), ("", ""));
    assert!(row.progress.abs() < 1e-6);
}

#[test]
fn the_initials_are_of_the_first_two_words_without_a_small_letter() {
    let cases = [
        ("Jovem Pan News", "JP"),
        ("Euronews em Português", "EP"),
        ("France 24", "F2"),
        ("Euronews", "EU"),
        ("euronews", "EU"),
        ("  La   Une ", "LU"),
        ("", ""),
    ];
    for (name, expected) in cases {
        assert_eq!(initials(name), expected, "{name:?}");
    }
}

#[test]
fn the_colour_of_a_name_stays_the_same_and_is_one_of_the_tiles() {
    let names = [
        "",
        "One",
        "La Une",
        "Jovem Pan News",
        "Euronews em Português",
    ];
    for name in names {
        let colour = hue(name);
        assert_eq!(colour, hue(name));
        assert!((0..HUES.cast_signed()).contains(&colour), "{name:?}");
    }
    assert_ne!(hue("a"), hue("b"));
}

#[test]
fn a_message_row_only_has_its_text() {
    let row = message_row("No channels");
    assert_eq!(row.name, "No channels");
    assert_eq!((row.number.as_str(), row.initials.as_str()), ("", ""));
    assert_eq!((row.programmes.as_str(), row.until.as_str()), ("", ""));
    assert!(!row.favourite);
}
