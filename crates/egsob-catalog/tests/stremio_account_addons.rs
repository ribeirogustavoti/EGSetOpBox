// SPDX-License-Identifier: GPL-3.0-only
//! The Stremio account's add-ons against a local HTTP server (Chat Master D-479).

mod server;

use egsob_catalog::{AccountAddon, AccountAnswer, AuthKey, StremioAccount};

const COLLECTION: &str = r#"{"result":{"addons":[
  {"transportUrl":"https://v3-cinemeta.strem.io/manifest.json","transportName":"",
   "manifest":{"id":"com.linvo.cinemeta","name":"Cinemeta"},"flags":{"official":true}},
  {"transportUrl":"https://torrentio.strem.fun/manifest.json","transportName":"",
   "manifest":{"id":"com.stremio.torrentio.addon","name":"Torrentio"},"flags":{}},
  {"transportUrl":"https://lite.example.org/manifest.json",
   "manifest":{"id":"org.example.lite","name":"Lite"}}
]}}"#;

const FORGOTTEN: &str = r#"{"error":{"code":1,"message":"Session does not exist"}}"#;

fn addon(url: &str, name: &str, official: bool) -> AccountAddon {
    AccountAddon {
        url: url.to_owned(),
        name: name.to_owned(),
        official,
    }
}

#[test]
fn the_addons_come_in_order_with_their_flag() {
    let (base, requests) = server::serve(vec![COLLECTION.to_owned()]).unwrap();
    let account = StremioAccount::new(&format!("{base}/api"));
    let answer = account.addons(&AuthKey::new("k-123".to_owned())).unwrap();
    assert_eq!(
        requests.recv().unwrap(),
        "POST /api/addonCollectionGet HTTP/1.1"
    );
    assert_eq!(
        answer,
        AccountAnswer::Done(vec![
            addon(
                "https://v3-cinemeta.strem.io/manifest.json",
                "Cinemeta",
                true
            ),
            addon(
                "https://torrentio.strem.fun/manifest.json",
                "Torrentio",
                false
            ),
            addon("https://lite.example.org/manifest.json", "Lite", false),
        ])
    );
}

#[test]
fn a_forgotten_session_is_refused_with_its_message() {
    let (base, _requests) = server::serve(vec![FORGOTTEN.to_owned()]).unwrap();
    let account = StremioAccount::new(&format!("{base}/api"));
    let answer = account.addons(&AuthKey::new("old".to_owned())).unwrap();
    assert_eq!(
        answer,
        AccountAnswer::Refused("Session does not exist".to_owned())
    );
}
