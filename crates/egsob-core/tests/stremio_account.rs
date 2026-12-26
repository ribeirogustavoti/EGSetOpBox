// SPDX-License-Identifier: GPL-3.0-only
//! Signing in to the Stremio account, importing its add-ons and signing out (Chat Master
//! D-478, D-479, D-483).

use std::fs;
use std::io::{self, BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::thread;
use std::time::{Duration, Instant};

use egsob_core::{
    STREMIO_KEY, SecretStatus, Store, StremioImport, StremioSignIn, stremio_account,
    stremio_sign_out,
};

const MANIFEST: &str =
    r#"{"id":"org.live","name":"Live","resources":["stream"],"types":["movie"]}"#;

fn temp_dir(name: &str) -> io::Result<PathBuf> {
    let dir = std::env::temp_dir().join(format!("egsob-account-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// Serves, on a local port, each path's body from `routes` (with `{base}` replaced by the
/// server's address), and 404 for other paths; its base URL.
fn serve(routes: Vec<(&'static str, String)>) -> io::Result<String> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let base = format!("http://{}", listener.local_addr()?);
    let routes: Vec<_> = (routes.into_iter())
        .map(|(path, body)| (path, body.replace("{base}", &base)))
        .collect();
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { return };
            let mut line = String::new();
            BufReader::new(&stream).read_line(&mut line).ok();
            let path = line.split(' ').nth(1).unwrap_or_default().to_owned();
            let response = match routes.iter().find(|(p, _)| *p == path) {
                Some((_, body)) => format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                ),
                None => "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                    .to_owned(),
            };
            stream.write_all(response.as_bytes()).ok();
        }
    });
    Ok(base)
}

/// Polls `poll` every 20 ms until it answers, for at most 10 s.
fn wait(mut poll: impl FnMut() -> Option<bool>) -> bool {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        if let Some(done) = poll() {
            return done;
        }
        assert!(Instant::now() < deadline, "timed out after 10 s");
        thread::sleep(Duration::from_millis(20));
    }
}

fn collection() -> String {
    r#"{"result":{"addons":[
      {"transportUrl":"{base}/official/manifest.json","manifest":{"name":"Cinemeta"},"flags":{"official":true}},
      {"transportUrl":"{base}/live/manifest.json","manifest":{"name":"Live"},"flags":{}},
      {"transportUrl":"{base}/gone/manifest.json","manifest":{"name":"Gone"},"flags":{}}
    ]}}"#
        .to_owned()
}

fn signed_in(store: &Store, base: &str) {
    let sign_in = StremioSignIn::start(base, " a@example.org ", "pw");
    assert!(wait(|| sign_in.poll(store)));
}

#[test]
fn a_sign_in_keeps_the_key_and_the_email() {
    let store = Store::open_in(&temp_dir("in").unwrap()).unwrap();
    let base = serve(vec![(
        "/login",
        r#"{"result":{"authKey":"k1"}}"#.to_owned(),
    )])
    .unwrap();
    assert_eq!(stremio_account(&store), None);
    signed_in(&store, &base);
    assert_eq!(stremio_account(&store), Some("a@example.org".to_owned()));
}

#[test]
fn a_refused_sign_in_keeps_nothing() {
    let store = Store::open_in(&temp_dir("refused").unwrap()).unwrap();
    let body = r#"{"error":{"code":3,"message":"Wrong passphrase"}}"#.to_owned();
    let base = serve(vec![("/login", body)]).unwrap();
    let sign_in = StremioSignIn::start(&base, "a@example.org", "pw");
    assert!(!wait(|| sign_in.poll(&store)));
    assert_eq!(stremio_account(&store), None);
}

#[test]
fn the_import_keeps_the_accounts_addons_that_answer() {
    let store = Store::open_in(&temp_dir("import").unwrap()).unwrap();
    let base = serve(vec![
        ("/login", r#"{"result":{"authKey":"k1"}}"#.to_owned()),
        ("/addonCollectionGet", collection()),
        ("/official/manifest.json", MANIFEST.to_owned()),
        ("/live/manifest.json", MANIFEST.to_owned()),
    ])
    .unwrap();
    assert!(StremioImport::start(&base, &store).is_none());
    signed_in(&store, &base);
    let import = StremioImport::start(&base, &store).unwrap();
    assert!(wait(|| import.poll(&store)));
    let addons = store.stremio_addons().unwrap();
    let names: Vec<_> = addons
        .iter()
        .map(|a| (a.name.as_str(), a.from_account))
        .collect();
    assert_eq!(names, [("Live", true)]);
}

#[test]
fn a_refused_key_is_forgotten_and_the_addons_stay() {
    let store = Store::open_in(&temp_dir("forgotten").unwrap()).unwrap();
    let refused = r#"{"error":{"code":1,"message":"Session does not exist"}}"#.to_owned();
    let base = serve(vec![
        ("/login", r#"{"result":{"authKey":"k1"}}"#.to_owned()),
        ("/addonCollectionGet", refused),
    ])
    .unwrap();
    signed_in(&store, &base);
    let import = StremioImport::start(&base, &store).unwrap();
    assert!(!wait(|| import.poll(&store)));
    assert_eq!(stremio_account(&store), None);
    assert_eq!(
        store.secret_status(STREMIO_KEY).unwrap(),
        SecretStatus::NotSet
    );
}

#[test]
fn signing_out_forgets_the_account_and_keeps_the_addons() {
    let store = Store::open_in(&temp_dir("out").unwrap()).unwrap();
    let base = serve(vec![
        ("/login", r#"{"result":{"authKey":"k1"}}"#.to_owned()),
        ("/addonCollectionGet", collection()),
        ("/live/manifest.json", MANIFEST.to_owned()),
        ("/logout", r#"{"result":{"success":true}}"#.to_owned()),
    ])
    .unwrap();
    signed_in(&store, &base);
    let import = StremioImport::start(&base, &store).unwrap();
    assert!(wait(|| import.poll(&store)));
    stremio_sign_out(&base, &store);
    assert_eq!(stremio_account(&store), None);
    assert_eq!(store.stremio_addons().unwrap().len(), 1);
}
