// SPDX-License-Identifier: GPL-3.0-only
//! Add-on manifests (Chat Master D-285, D-310).

use egsob_addons::{AddonError, Catalog, ChannelSource, Script, is_newer, parse_manifest};

const HEADER: &str = r#"
[addon]
id = "channel.example-1"
name = "Example"
version = "1.2.0"
api = 1
"#;

fn manifest(rest: &str) -> String {
    format!("{HEADER}{rest}")
}

fn invalid_reason(text: &str) -> String {
    match parse_manifest(text) {
        Err(AddonError::Invalid(reason)) => reason,
        other => panic!("expected an invalid manifest, got {other:?}"),
    }
}

#[test]
fn a_full_manifest_is_read() {
    let text = manifest(
        r#"description = "Example channels"
languages = ["en", "pt"]

[[channel]]
name = "News"
url = "https://example.org/live.m3u8"
number = 101
group = "News"
epg_id = "News.example@SD"

[[channel]]
name = "Live"
youtube = "@example"

[[channel]]
name = "Scripted"
resolve = "resolve_live"

[script]
entry = "main.rhai"
net_allow = ["example.org"]
"#,
    );
    let manifest = parse_manifest(&text).unwrap();
    assert_eq!(manifest.addon.id, "channel.example-1");
    assert_eq!(manifest.addon.languages, ["en", "pt"]);
    let sources: Vec<_> = manifest.channels.iter().map(|c| c.source.clone()).collect();
    assert_eq!(
        sources,
        [
            ChannelSource::Url("https://example.org/live.m3u8".to_owned()),
            ChannelSource::YouTube("@example".to_owned()),
            ChannelSource::Resolve("resolve_live".to_owned()),
        ]
    );
    assert_eq!(manifest.channels[0].number, Some(101));
    assert_eq!(manifest.channels[0].group.as_deref(), Some("News"));
    assert_eq!(
        manifest.channels[0].epg_id.as_deref(),
        Some("News.example@SD")
    );
    assert_eq!(manifest.channels[1].epg_id, None);
    assert_eq!(
        manifest.script,
        Some(Script {
            entry: "main.rhai".to_owned(),
            net_allow: vec!["example.org".to_owned()],
            account: None,
            widevine: false,
            account_label: None,
            test: None,
        })
    );
}

#[test]
fn tables_of_later_kinds_are_ignored() {
    let text = manifest(
        r#"
[[channel]]
name = "News"
url = "https://example.org/live.m3u8"

[[stremio]]
transport_url = "https://example.org/manifest.json"
"#,
    );
    assert_eq!(parse_manifest(&text).unwrap().channels.len(), 1);
}

#[test]
fn unknown_fields_are_rejected() {
    let text = manifest("colour = \"red\"\n[[channel]]\nname = \"A\"\nurl = \"https://a.b/c\"\n");
    assert!(matches!(parse_manifest(&text), Err(AddonError::Toml(_))));
}

#[test]
fn the_id_version_and_api_are_checked() {
    let channel = "[[channel]]\nname = \"A\"\nurl = \"https://a.b/c\"\n";
    let bad_id = format!("{}{channel}", HEADER.replace("channel.example-1", "Bad_Id"));
    assert!(invalid_reason(&bad_id).starts_with("id \"Bad_Id\""));
    let bad_version = format!("{}{channel}", HEADER.replace("1.2.0", "1.2"));
    assert!(invalid_reason(&bad_version).starts_with("version \"1.2\""));
    let bad_api = format!("{}{channel}", HEADER.replace("api = 1", "api = 4"));
    assert!(invalid_reason(&bad_api).starts_with("api 4 is not supported"));
}

#[test]
fn channels_need_exactly_one_source_and_resolve_a_script() {
    assert_eq!(
        invalid_reason(&manifest("")),
        "there is no [[channel]] or [[catalog]]"
    );
    let both = manifest("[[channel]]\nname = \"A\"\nurl = \"https://a.b/c\"\nyoutube = \"@a\"\n");
    assert!(invalid_reason(&both).contains("exactly one of url, youtube and resolve"));
    let no_script = manifest("[[channel]]\nname = \"A\"\nresolve = \"live\"\n");
    assert_eq!(
        invalid_reason(&no_script),
        "channel \"A\" uses resolve but there is no [script]"
    );
}

#[test]
fn a_licence_server_goes_with_a_url() {
    let channel = |lines: &str| manifest(&format!("[[channel]]\nname = \"A\"\n{lines}\n"));
    let good = channel("url = \"https://a.b/c.mpd\"\nlicence = \"https://a.b/wv\"");
    let channels = parse_manifest(&good).unwrap().channels;
    assert_eq!(channels[0].licence.as_deref(), Some("https://a.b/wv"));
    let plain = channel("url = \"https://a.b/c.mpd\"\nlicence = \"http://a.b/wv\"");
    assert_eq!(
        invalid_reason(&plain),
        "channel \"A\": licence is not an HTTPS URL"
    );
    let youtube = channel("youtube = \"@a\"\nlicence = \"https://a.b/wv\"");
    assert_eq!(
        invalid_reason(&youtube),
        "channel \"A\": licence goes only with url"
    );
}

#[test]
fn an_account_needs_api_2_and_protected_streams_an_account() {
    let script = "[[channel]]\nname = \"A\"\nresolve = \"a\"\n[script]\nentry = \"m.rhai\"\n";
    let account = manifest(&format!("{script}account = \"auvio\"\nwidevine = true\n"));
    assert_eq!(invalid_reason(&account), "[script] account needs api 2");
    let read = parse_manifest(&account.replace("api = 1", "api = 2")).unwrap();
    let read = read.script.unwrap();
    assert_eq!(
        (read.account.as_deref(), read.widevine),
        (Some("auvio"), true)
    );
    let alone = manifest(&format!("{script}widevine = true\n"));
    assert_eq!(invalid_reason(&alone), "[script] widevine needs an account");
}

#[test]
fn a_script_may_name_its_test_and_its_account_label() {
    let script = "[[channel]]\nname = \"A\"\nresolve = \"a\"\n[script]\nentry = \"m.rhai\"\n";
    let full = manifest(&format!(
        "{script}account = \"auvio\"\naccount_label = \"E-mail\"\ntest = \"a\"\n"
    ))
    .replace("api = 1", "api = 2");
    let read = parse_manifest(&full).unwrap().script.unwrap();
    assert_eq!(
        (read.account_label.as_deref(), read.test.as_deref()),
        (Some("E-mail"), Some("a"))
    );
    let tested = parse_manifest(&manifest(&format!("{script}test = \"a\"\n"))).unwrap();
    assert_eq!(tested.script.unwrap().test.as_deref(), Some("a"));
    let label = manifest(&format!("{script}account_label = \"E-mail\"\n"));
    assert_eq!(
        invalid_reason(&label),
        "[script] account_label needs an account"
    );
}

#[test]
fn versions_are_ordered_as_semantic_versions() {
    assert!(is_newer("1.1.0", "1.0.0"));
    assert!(is_newer("1.10.0", "1.9.3"));
    assert!(!is_newer("1.0.0", "1.0.0"));
    assert!(!is_newer("1.0.0", "1.0.1"));
    assert!(!is_newer("2.0", "1.0.0"));
    assert!(!is_newer("2.0.0", "x"));
}

#[test]
fn an_api_3_add_on_may_give_catalogs_without_channels() {
    let api3 = HEADER.replace("api = 1", "api = 3");
    let catalogs = "[[catalog]]\nid = \"documentaries\"\nname = \"Documentaries\"\n\n\
        [[catalog]]\nid = \"news\"\nname = \"News\"\n";
    let script = "[script]\nentry = \"main.rhai\"\nnet_allow = [\"example.org\"]\n";
    let read = parse_manifest(&format!("{api3}{catalogs}{script}")).unwrap();
    assert_eq!(read.channels.len(), 0);
    assert_eq!(
        read.catalogs,
        [
            Catalog {
                id: "documentaries".to_owned(),
                name: "Documentaries".to_owned(),
            },
            Catalog {
                id: "news".to_owned(),
                name: "News".to_owned(),
            },
        ]
    );
    let needs = "[[catalog]] needs api 3 and a [script]";
    let api2 = HEADER.replace("api = 1", "api = 2");
    assert_eq!(invalid_reason(&format!("{api2}{catalogs}{script}")), needs);
    assert_eq!(invalid_reason(&format!("{api3}{catalogs}")), needs);
    let repeated = format!("{api3}{catalogs}[[catalog]]\nid = \"news\"\nname = \"More\"\n{script}");
    assert_eq!(
        invalid_reason(&repeated),
        "catalog id \"news\" is empty or repeated"
    );
}
