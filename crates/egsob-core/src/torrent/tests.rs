// SPDX-License-Identifier: GPL-3.0-only

use super::{DEFAULT_CACHE_MB, DEFAULT_UPLOAD_KB, config};

#[test]
fn the_settings_give_the_limits() {
    let config = config(Some("128"), Some("512"));
    assert_eq!(config.cache_bytes, 128 * 1024 * 1024);
    assert_eq!(config.upload_bytes_per_second, 512 * 1024);
}

#[test]
fn a_missing_or_wrong_setting_gives_the_default() {
    let config = config(None, Some("fast"));
    assert_eq!(config.cache_bytes, DEFAULT_CACHE_MB * 1024 * 1024);
    assert_eq!(config.upload_bytes_per_second, DEFAULT_UPLOAD_KB * 1024);
}

#[test]
fn the_defaults_are_256_mib_and_1_mib_a_second() {
    let config = config(None, None);
    assert_eq!(config.cache_bytes, 256 * 1024 * 1024);
    assert_eq!(config.upload_bytes_per_second, 1024 * 1024);
}
