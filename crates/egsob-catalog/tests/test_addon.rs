// SPDX-License-Identifier: GPL-3.0-only
//! The test add-on in `stremio/test` (Chat Master D-334) reads as a Stremio add-on.

mod server;

use egsob_catalog::{StreamTarget, Stremio};

const MANIFEST: &str = include_str!("../../../stremio/test/manifest.json");
const CATALOG: &str = include_str!("../../../stremio/test/catalog/movie/blender.json");
const BUNNY: &str = include_str!("../../../stremio/test/meta/movie/tt1254207.json");
const SINTEL: &str = include_str!("../../../stremio/test/meta/movie/tt1727587.json");
const BUNNY_STREAMS: &str = include_str!("../../../stremio/test/stream/movie/tt1254207.json");
const SINTEL_STREAMS: &str = include_str!("../../../stremio/test/stream/movie/tt1727587.json");

#[test]
fn the_test_addon_has_a_catalog_of_two_movies_with_their_meta() {
    let bodies = [MANIFEST, CATALOG, BUNNY, SINTEL]
        .map(str::to_owned)
        .to_vec();
    let (base, _requests) = server::serve(bodies).unwrap();
    let addon = Stremio::new(&format!("{base}/manifest.json")).unwrap();
    let manifest = addon.manifest().unwrap();
    assert_eq!(manifest.name, "EGSetOpBox test");
    assert!(manifest.answers("stream", "movie", "tt1254207"));
    assert!(manifest.answers("meta", "movie", "tt1727587"));
    let catalog = &manifest.catalogs[0];
    assert_eq!(
        (catalog.kind.as_str(), catalog.id.as_str()),
        ("movie", "blender")
    );
    assert_eq!(
        (catalog.name.as_str(), catalog.required),
        ("Blender open movies", false)
    );
    let titles = addon.catalog("movie", "blender", None).unwrap();
    let names: Vec<&str> = titles.iter().map(|title| title.name.as_str()).collect();
    assert_eq!(names, ["Big Buck Bunny", "Sintel"]);
    for (title, minutes) in titles.iter().zip([10, 14]) {
        let meta = addon.meta("movie", &title.id).unwrap();
        assert_eq!(meta.preview.name, title.name);
        assert_eq!(meta.runtime_minutes, Some(minutes));
        assert!(meta.background.is_some() && !meta.overview.is_empty());
    }
}

#[test]
fn each_test_movie_has_a_file_a_video_and_a_torrent() {
    let bodies = [BUNNY_STREAMS, SINTEL_STREAMS].map(str::to_owned).to_vec();
    let (base, _requests) = server::serve(bodies).unwrap();
    let addon = Stremio::new(&format!("{base}/manifest.json")).unwrap();
    for (id, file) in [
        ("tt1254207", "bbb_sunflower_1080p_30fps_normal.mp4"),
        ("tt1727587", "sintel-2048-stereo.mp4"),
    ] {
        let streams = addon.streams("movie", id).unwrap();
        assert_eq!(streams.len(), 3, "{id}");
        assert!(
            matches!(&streams[0].target, StreamTarget::Url(url) if url.ends_with(file)),
            "{id}"
        );
        assert!(
            matches!(streams[1].target, StreamTarget::YouTube(_)),
            "{id}"
        );
        assert!(
            matches!(streams[2].target, StreamTarget::Torrent(_)),
            "{id}"
        );
        assert!(
            streams
                .iter()
                .all(|stream| stream.name == "EGSetOpBox test")
        );
    }
}
