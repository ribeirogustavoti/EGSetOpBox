// SPDX-License-Identifier: GPL-3.0-only
//! The index of the add-ons' updates (Chat Master D-368).

use egsob_resolver::{AddonRelease, parse_addon_index};

const SHA: &str = "947dd2ffd5e0f8981c766a69fd99e1926338e87351e61af403918ae368e26d42";

fn entry(id: &str, file: &str, sha256: &str) -> String {
    format!(r#"{{"id": "{id}", "version": "1.1.0", "file": "{file}", "sha256": "{sha256}"}}"#)
}

#[test]
fn the_index_lists_each_add_on() {
    let text = format!(
        r#"{{"addons": [{}, {}]}}"#,
        entry("euronews.pt", "euronews.pt-1.1.0.zip", SHA),
        entry("rtbf.auvio", "rtbf.auvio-1.1.0.zip", &SHA.to_uppercase())
    );
    let index = parse_addon_index(&text).unwrap();
    assert_eq!(index.len(), 2);
    assert_eq!(
        index[1],
        AddonRelease {
            id: "rtbf.auvio".to_owned(),
            version: "1.1.0".to_owned(),
            file: "rtbf.auvio-1.1.0.zip".to_owned(),
            sha256: SHA.to_owned(),
        }
    );
    assert_eq!(parse_addon_index(r#"{"addons": []}"#).unwrap(), Vec::new());
}

#[test]
fn a_bad_index_or_entry_is_refused() {
    let bad = |entries: &str| parse_addon_index(&format!(r#"{{"addons": [{entries}]}}"#));
    assert_eq!(parse_addon_index("{}").unwrap_err(), "no list of add-ons");
    assert!(parse_addon_index("not json").is_err());
    assert_eq!(
        bad(r#"{"id": "a"}"#).unwrap_err(),
        "an add-on without version"
    );
    for (id, file) in [
        ("../a", "a.zip"),
        ("a", "../a.zip"),
        ("a", "a.tar"),
        ("A", "a.zip"),
    ] {
        assert!(bad(&entry(id, file, SHA)).is_err(), "{id} {file}");
    }
    assert_eq!(
        bad(&entry("a", "a.zip", "12ab")).unwrap_err(),
        "add-on a: a bad SHA-256"
    );
}
