// SPDX-License-Identifier: GPL-3.0-only
//! XMLTV guides: programmes of the wanted channels and their times.

use egsob_epg::{Programme, parse_guide, parse_time};

const GUIDE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<tv date="20261214">
  <channel id="JovemPanNews.br@SD"><display-name>Jovem Pan NEWS</display-name></channel>
  <programme start="20261214050000 +0000" stop="20261214060000 +0000" channel="JovemPanNews.br@SD">
    <title lang="pt">Jornal da Manh&#227; &amp; mais</title>
    <title lang="en">Morning news</title>
    <desc lang="pt"> Not&#xED;cias <![CDATA[<ao vivo>]]> </desc>
    <desc lang="en">Live news</desc>
    <live/>
  </programme>
  <programme start="20261214060000 +0100" stop="20261214070000 +0100" channel="JovemPanNews.br@SD">
    <title>Pânico</title>
  </programme>
  <programme start="20261214060000 +0000" stop="20261214070000 +0000" channel="Other.br@SD">
    <title>Not wanted</title>
  </programme>
  <programme start="bad" stop="20261214070000 +0000" channel="JovemPanNews.br@SD">
    <title>Bad time</title>
  </programme>
  <programme start="20261214080000 +0000" stop="20261214090000 +0000" channel="JovemPanNews.br@SD">
    <desc>No title</desc>
  </programme>
</tv>
"#;

#[test]
fn reads_the_first_title_and_description_of_the_wanted_channels() {
    let programmes = parse_guide(GUIDE.as_bytes(), &["JovemPanNews.br@SD"]).unwrap();
    assert_eq!(
        programmes,
        [
            Programme {
                channel: "JovemPanNews.br@SD".to_owned(),
                start: 1_797_224_400,
                stop: 1_797_228_000,
                title: "Jornal da Manhã & mais".to_owned(),
                description: Some("Notícias <ao vivo>".to_owned()),
            },
            Programme {
                channel: "JovemPanNews.br@SD".to_owned(),
                start: 1_797_224_400,
                stop: 1_797_228_000,
                title: "Pânico".to_owned(),
                description: None,
            },
        ]
    );
    assert_eq!(
        parse_guide(GUIDE.as_bytes(), &[]).unwrap(),
        Vec::<Programme>::new()
    );
}

#[test]
fn a_broken_guide_is_an_error() {
    let broken = "<tv><programme channel=\"a\" start=\"20261214050000\" stop=\"20261214060000\"><title>x</desc></programme></tv>";
    let error = parse_guide(broken.as_bytes(), &["a"]).unwrap_err();
    assert!(error.to_string().starts_with("guide XML: "), "{error}");
}

#[test]
fn times_are_unix_seconds_in_utc() {
    assert_eq!(parse_time("19700101000000 +0000"), Some(0));
    assert_eq!(parse_time("19700101000000"), Some(0));
    assert_eq!(parse_time("20261214050000 +0000"), Some(1_797_224_400));
    assert_eq!(parse_time("20261214060000 +0100"), Some(1_797_224_400));
    assert_eq!(parse_time("20261214020000 -0300"), Some(1_797_224_400));
    assert_eq!(parse_time("20240229235959 +0000"), Some(1_709_251_199));
    assert_eq!(parse_time("2026121405 +0000"), None);
    assert_eq!(parse_time("20261314050000 +0000"), None);
    assert_eq!(parse_time("20261214050000 0100"), None);
}
