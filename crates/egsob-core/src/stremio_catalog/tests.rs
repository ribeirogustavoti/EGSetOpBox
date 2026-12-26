// SPDX-License-Identifier: GPL-3.0-only
//! The community add-ons already on the box are left out, but not the hidden ones (D-483).

use std::fs;

use egsob_catalog::{CommunityAddon as Listed, CommunityList};

use super::not_on_box;
use crate::store::Store;

fn listed(name: &str) -> Listed {
    Listed {
        url: format!("https://{name}.example.org/manifest.json"),
        name: name.to_owned(),
        description: String::new(),
        types: Vec::new(),
    }
}

#[test]
fn the_box_addons_are_left_out_and_the_hidden_ones_listed() {
    let dir = std::env::temp_dir().join(format!("egsob-not-on-box-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let store = Store::open_in(&dir).unwrap();
    let (box_url, hidden_url) = (listed("box").url, listed("hidden").url);
    store.add_stremio(&box_url, "Box").unwrap();
    store.mirror_stremio(&[(&hidden_url, "Hidden")]).unwrap();
    let addons = store.stremio_addons().unwrap();
    let hidden = addons.iter().find(|addon| addon.url == hidden_url).unwrap();
    store.remove_stremio(hidden.id).unwrap();
    let list = CommunityList {
        addons: vec![listed("box"), listed("new"), listed("hidden")],
        configurable: 2,
    };
    let names: Vec<String> = (not_on_box(&store, list).into_iter())
        .map(|addon| addon.name)
        .collect();
    assert_eq!(names, ["new", "hidden"]);
    fs::remove_dir_all(dir).unwrap();
}
