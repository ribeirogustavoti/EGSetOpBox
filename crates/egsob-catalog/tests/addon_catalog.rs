// SPDX-License-Identifier: GPL-3.0-only
//! Stremio's community add-ons against a local HTTP server (Chat Master D-480).

mod server;

use egsob_catalog::{CatalogError, CommunityAddon, community_addons};

const LIST: &str = r#"{"addons":[
  {"transportUrl":"https://one.example.org/manifest.json","transportName":"http",
   "manifest":{"id":"org.example.one","name":"One","description":"Films in the public domain",
               "types":["movie","series"],"version":"1.0.0"}},
  {"transportUrl":"https://setup.example.org/manifest.json",
   "manifest":{"id":"org.example.setup","name":"Setup","types":["movie"],
               "behaviorHints":{"configurable":true,"configurationRequired":true}}},
  {"transportUrl":"https://two.example.org/manifest.json",
   "manifest":{"id":"org.example.two","name":"Two","behaviorHints":{"configurable":true}}}
]}"#;

#[test]
fn the_addons_that_need_no_configuration_come_in_order() {
    let (base, requests) = server::serve(vec![LIST.to_owned()]).unwrap();
    let list = community_addons(&format!("{base}/addon_catalog/all/community.json")).unwrap();
    assert_eq!(
        requests.recv().unwrap(),
        "GET /addon_catalog/all/community.json HTTP/1.1"
    );
    let one = CommunityAddon {
        url: "https://one.example.org/manifest.json".to_owned(),
        name: "One".to_owned(),
        description: "Films in the public domain".to_owned(),
        types: vec!["movie".to_owned(), "series".to_owned()],
    };
    let two = CommunityAddon {
        url: "https://two.example.org/manifest.json".to_owned(),
        name: "Two".to_owned(),
        description: String::new(),
        types: Vec::new(),
    };
    assert_eq!(list.addons, vec![one, two]);
    assert_eq!(list.configurable, 1);
}

#[test]
fn an_answer_that_is_not_the_list_is_refused() {
    let (base, _requests) = server::serve(vec![r#"{"metas":[]}"#.to_owned()]).unwrap();
    let error = community_addons(&base).unwrap_err();
    assert!(matches!(error, CatalogError::Json { .. }), "{error}");
    assert!(error.to_string().starts_with("stremio community add-ons: "));
}

#[test]
fn a_server_that_cannot_be_reached_is_an_http_error() {
    let error = community_addons("http://127.0.0.1:1/community.json").unwrap_err();
    assert!(matches!(error, CatalogError::Http { .. }), "{error}");
}
