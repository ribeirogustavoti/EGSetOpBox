// SPDX-License-Identifier: GPL-3.0-only
//! The guide downloaded from a local HTTP server and stored for the add-on channels with a
//! guide id (Chat Master D-311).

use std::fs;
use std::io::{self, Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use egsob_core::{
    CoreError, GuideUpdates, LoadedAddons, Programme, Store, TestItem, TestSource, channel_list,
    update_guide,
};

/// A gzip guide (stored, not compressed) with one programme for `News.a@SD` and one for an
/// unknown channel.
const GUIDE: &str = r#"<tv>
<programme start="20261214050000 +0000" stop="20261214060000 +0000" channel="News.a@SD"><title>Morning</title><desc>The news</desc></programme>
<programme start="20261214050000 +0000" stop="20261214060000 +0000" channel="Other@SD"><title>Other</title></programme>
</tv>"#;

/// `text` as a gzip member with one stored (uncompressed) deflate block.
fn gzip(text: &str) -> Vec<u8> {
    let data = text.as_bytes();
    let length = u16::try_from(data.len()).unwrap_or(u16::MAX);
    let mut out = vec![0x1f, 0x8b, 8, 0, 0, 0, 0, 0, 0, 255, 1];
    out.extend_from_slice(&length.to_le_bytes());
    out.extend_from_slice(&(!length).to_le_bytes());
    out.extend_from_slice(data);
    out.extend_from_slice(&crc32(data).to_le_bytes());
    out.extend_from_slice(&u32::from(length).to_le_bytes());
    out
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = !0u32;
    for byte in data {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            crc = if crc & 1 == 1 {
                (crc >> 1) ^ 0xedb8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

/// Serves `body` to every request on a local port; the URL of the guide.
fn serve(body: Vec<u8>) -> io::Result<String> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let url = format!("http://{}/guide.xml.gz", listener.local_addr()?);
    thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let mut request = [0; 1024];
            let _request_length = stream.read(&mut request);
            let head = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            stream.write_all(head.as_bytes()).ok();
            stream.write_all(&body).ok();
        }
    });
    Ok(url)
}

/// A state directory with an add-on `a.news` whose channel `One` has the guide id
/// `News.a@SD` and whose channel `Two` has none, and its add-ons folder.
fn dirs(name: &str) -> io::Result<(PathBuf, PathBuf)> {
    let root = std::env::temp_dir().join(format!("egsob-core-guide-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let addons = root.join("addons");
    fs::create_dir_all(addons.join("a.news"))?;
    fs::write(
        addons.join("a.news").join("manifest.toml"),
        "[addon]\nid = \"a.news\"\nname = \"News\"\nversion = \"1.0.0\"\napi = 1\n\
         [[channel]]\nname = \"One\"\nurl = \"https://a/1\"\nnumber = 1\nepg_id = \"News.a@SD\"\n\
         [[channel]]\nname = \"Two\"\nurl = \"https://a/2\"\nnumber = 2\n",
    )?;
    let state = root.join("state");
    fs::create_dir_all(&state)?;
    Ok((addons, state))
}

fn test_item() -> TestItem {
    TestItem {
        title: "Test".to_owned(),
        source: TestSource::Url("/srv/test.mp4".to_owned()),
    }
}

/// The titles of the programmes of each listed channel on 2026-12-14 from 05:30 UTC.
fn titles(store: &Store, addons: &Path) -> Result<Vec<Vec<String>>, CoreError> {
    let loaded = LoadedAddons::load(addons, Some(store));
    let channels = channel_list(vec![test_item()], &loaded, Some(store));
    let mut titles = Vec::new();
    for channel in &channels {
        let programmes = store.programmes(channel, 1_797_227_000, 1_797_227_001)?;
        titles.push(
            programmes
                .into_iter()
                .map(|programme| programme.title)
                .collect(),
        );
    }
    Ok(titles)
}

#[test]
fn the_guide_is_stored_for_the_channels_with_a_guide_id() {
    let (addons, state) = dirs("update").unwrap();
    let store = Store::open_in(&state).unwrap();
    let loaded = LoadedAddons::load(&addons, Some(&store));
    let _listed = channel_list(Vec::new(), &loaded, Some(&store));
    let guide_channels = loaded.guide_channels();
    assert_eq!(guide_channels.len(), 1);
    let url = serve(gzip(GUIDE)).unwrap();
    assert_eq!(update_guide(&store, &url, &guide_channels).unwrap(), 1);
    assert_eq!(
        titles(&store, &addons).unwrap(),
        [vec!["Morning".to_owned()], vec![], vec![]]
    );
    let morning = Programme {
        start: 1_797_224_400,
        stop: 1_797_228_000,
        title: "Morning".to_owned(),
        description: Some("The news".to_owned()),
    };
    let channels = channel_list(Vec::new(), &loaded, Some(&store));
    assert_eq!(
        store.programmes(&channels[0], 0, i64::MAX).unwrap(),
        [morning]
    );
    let failed = update_guide(&store, "http://127.0.0.1:9/guide.xml.gz", &guide_channels);
    assert!(failed.is_err());
    assert_eq!(titles(&store, &addons).unwrap()[0], ["Morning"]);
}

#[test]
fn the_updates_run_on_their_own_thread() {
    let (addons, state) = dirs("thread").unwrap();
    let store = Store::open_in(&state).unwrap();
    let loaded = LoadedAddons::load(&addons, Some(&store));
    let _listed = channel_list(Vec::new(), &loaded, Some(&store));
    let url = serve(gzip(GUIDE)).unwrap();
    let updates = GuideUpdates::start_from(&url, &state, loaded.guide_channels());
    let deadline = Instant::now() + Duration::from_secs(10);
    while !updates.updated() {
        assert!(Instant::now() < deadline, "no guide after 10 s");
        thread::sleep(Duration::from_millis(20));
    }
    assert!(!updates.updated());
    assert_eq!(titles(&store, &addons).unwrap()[0], ["Morning"]);
}
