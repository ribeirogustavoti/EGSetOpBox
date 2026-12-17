// SPDX-License-Identifier: GPL-3.0-only

use std::fs;
use std::time::{Duration, Instant, SystemTime};

use super::Reload;

#[test]
fn an_update_is_loaded_once_and_only_when_nothing_plays() {
    let dir = std::env::temp_dir().join(format!("egsob-reload-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let stamp = dir.join("updated");
    let start = Instant::now();
    let mut reload = Reload::watch(&dir);
    assert!(!reload.due(true, start));
    fs::write(&stamp, "x.tv").unwrap();
    assert!(
        !reload.due(true, start + Duration::from_secs(30)),
        "looked a minute later"
    );
    let minute = start + Duration::from_mins(1);
    assert!(!reload.due(false, minute), "something plays");
    assert!(reload.due(true, minute + Duration::from_secs(1)));
    assert!(!reload.due(true, minute + Duration::from_secs(2)));
    let later = SystemTime::now() + Duration::from_secs(5);
    let file = fs::File::options().write(true).open(&stamp).unwrap();
    file.set_modified(later).unwrap();
    assert!(reload.due(true, minute + Duration::from_mins(1)));
    fs::remove_dir_all(dir).ok();
}
