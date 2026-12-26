// SPDX-License-Identifier: GPL-3.0-only
//! Reading Stremio's community add-ons without those already on the box (Chat Master
//! D-480, D-483, D-487).

use std::fs;
use std::io::{self, BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::thread;
use std::time::{Duration, Instant};

use egsob_core::{Browsed, CommunityAddon, Store, StremioBrowse};

const LIST: &str = r#"{"addons":[
  {"transportUrl":"https://box.example.org/manifest.json","manifest":{"name":"Box"}},
  {"transportUrl":"https://new.example.org/manifest.json",
   "manifest":{"name":"New","description":"Films","types":["movie"]}},
  {"transportUrl":"https://hidden.example.org/manifest.json","manifest":{"name":"Hidden"}},
  {"transportUrl":"https://setup.example.org/manifest.json",
   "manifest":{"name":"Setup","behaviorHints":{"configurationRequired":true}}}
]}"#;

fn temp_dir(name: &str) -> io::Result<PathBuf> {
    let dir = std::env::temp_dir().join(format!("egsob-browse-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// Serves `body` (200 OK) to every request on a local port; its base URL.
fn serve(body: &'static str) -> io::Result<String> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let base = format!("http://{}", listener.local_addr()?);
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { return };
            BufReader::new(&stream).read_line(&mut String::new()).ok();
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            stream.write_all(response.as_bytes()).ok();
        }
    });
    Ok(base)
}

/// Polls `browse` every 20 ms until it answers, for at most 10 s.
fn wait(browse: &StremioBrowse, store: &Store) -> Browsed {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        if let Some(browsed) = browse.poll(store) {
            return browsed;
        }
        assert!(Instant::now() < deadline, "timed out after 10 s");
        thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn the_list_comes_without_the_addons_that_need_configuration() {
    let store = Store::open_in(&temp_dir("list").unwrap()).unwrap();
    let browse = StremioBrowse::start(&format!("{}/community.json", serve(LIST).unwrap()));
    let Browsed::Addons(addons) = wait(&browse, &store) else {
        panic!("the list was not read");
    };
    let names: Vec<&str> = addons.iter().map(|addon| addon.name.as_str()).collect();
    assert_eq!(names, ["Box", "New", "Hidden"]);
    let new = CommunityAddon {
        url: "https://new.example.org/manifest.json".to_owned(),
        name: "New".to_owned(),
        description: "Films".to_owned(),
        types: vec!["movie".to_owned()],
    };
    assert_eq!(addons[1], new);
}

#[test]
fn a_list_that_cannot_be_read_fails() {
    let store = Store::open_in(&temp_dir("failed").unwrap()).unwrap();
    let browse = StremioBrowse::start("http://127.0.0.1:1/community.json");
    assert_eq!(wait(&browse, &store), Browsed::Failed);
}
