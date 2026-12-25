// SPDX-License-Identifier: GPL-3.0-only
//! Images downloaded once into a folder that keeps within its limit (Chat Master D-329).

mod server;

use std::fs;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use egsob_catalog::ImageCache;

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("egsob-images-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    dir
}

#[test]
fn an_image_is_downloaded_once_and_named_by_its_url() {
    let dir = temp_dir("once");
    let (base, requests) = server::serve(vec!["poster bytes".to_owned()]).unwrap();
    let cache = ImageCache::new(&dir, 1024);
    let url = format!("{base}/t/p/w342/abc.JPG");
    let path = cache.fetch(&url).unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), "poster bytes");
    assert_eq!(path, cache.path(&url));
    assert_eq!(path.extension().and_then(|e| e.to_str()), Some("jpg"));
    assert_eq!(path.file_stem().map(std::ffi::OsStr::len), Some(64));
    assert_eq!(cache.fetch(&url).unwrap(), path);
    assert!(
        requests
            .recv()
            .unwrap()
            .starts_with("GET /t/p/w342/abc.JPG")
    );
    assert!(
        requests.try_recv().is_err(),
        "the second fetch must not download"
    );
    assert_eq!(
        cache
            .path("https://host/poster?size=1")
            .extension()
            .and_then(|e| e.to_str()),
        Some("jpg")
    );
    assert_eq!(
        cache
            .path("https://host/a.png")
            .extension()
            .and_then(|e| e.to_str()),
        Some("png")
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_least_recently_used_images_go_past_the_limit() {
    let dir = temp_dir("trim");
    fs::create_dir_all(&dir).unwrap();
    let old = SystemTime::now() - Duration::from_secs(3600);
    for (name, age) in [("a.jpg", 3), ("b.jpg", 2), ("c.jpg", 1)] {
        let path = dir.join(name);
        fs::write(&path, [0_u8; 10]).unwrap();
        fs::File::options()
            .append(true)
            .open(&path)
            .unwrap()
            .set_modified(old + Duration::from_secs(60 * (4 - age)))
            .unwrap();
    }
    ImageCache::new(&dir, 20).trim().unwrap();
    let mut left: Vec<String> = fs::read_dir(&dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    left.sort();
    assert_eq!(left, ["b.jpg", "c.jpg"]);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_failed_download_writes_nothing() {
    let dir = temp_dir("failed");
    let error = ImageCache::new(&dir, 1024)
        .fetch("http://127.0.0.1:9/a.jpg")
        .unwrap_err();
    assert!(
        error.to_string().starts_with("http://127.0.0.1:9/a.jpg: "),
        "{error}"
    );
    assert!(!dir.exists());
}

#[test]
fn loads_of_one_image_at_once_all_succeed() {
    const LOADS: usize = 8;
    const ROUNDS: usize = 4;
    let dir = temp_dir("at-once");
    let bodies = vec!["poster bytes".repeat(4096); LOADS * ROUNDS];
    let (base, _requests) = server::serve(bodies).unwrap();
    let cache = ImageCache::new(&dir, 1024 * 1024);
    for round in 0..ROUNDS {
        let url = format!("{base}/poster-{round}.jpg");
        let start = std::sync::Barrier::new(LOADS);
        let results: Vec<_> = std::thread::scope(|scope| {
            let loads: Vec<_> = (0..LOADS)
                .map(|_| {
                    scope.spawn(|| {
                        start.wait();
                        cache.fetch(&url)
                    })
                })
                .collect();
            loads.into_iter().map(|load| load.join().unwrap()).collect()
        });
        for result in results {
            assert_eq!(result.unwrap(), cache.path(&url));
        }
        let left: Vec<PathBuf> = fs::read_dir(&dir)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect();
        assert_eq!(left, [cache.path(&url)], "only the image is left");
        fs::remove_dir_all(&dir).unwrap();
    }
}
