// SPDX-License-Identifier: GPL-3.0-only
//! Tool names, release files for this machine and paths.

use std::path::Path;

use egsob_resolver::{Tool, ToolPaths};

#[test]
fn tools_live_in_their_own_directories() {
    let paths = ToolPaths::new("/var/lib/egsob");
    assert_eq!(
        paths.binary(Tool::Deno),
        Path::new("/var/lib/egsob/deno/deno")
    );
    assert_eq!(
        paths.binary(Tool::YtDlp),
        Path::new("/var/lib/egsob/yt-dlp/yt-dlp")
    );
    assert_eq!(paths.dir(Tool::YtDlp), Path::new("/var/lib/egsob/yt-dlp"));
}

#[test]
fn release_files_match_this_machine() {
    let (deno, yt_dlp) = if std::env::consts::ARCH == "aarch64" {
        ("deno-aarch64-unknown-linux-gnu.zip", "yt-dlp_linux_aarch64")
    } else {
        ("deno-x86_64-unknown-linux-gnu.zip", "yt-dlp_linux")
    };
    assert_eq!(Tool::Deno.asset(), deno);
    assert_eq!(Tool::YtDlp.asset(), yt_dlp);
    assert!(
        Tool::Deno
            .sums_url()
            .ends_with(&format!("{deno}.sha256sum"))
    );
    assert!(
        Tool::YtDlp
            .sums_url()
            .ends_with("/releases/latest/download/SHA2-256SUMS")
    );
    assert!(
        Tool::YtDlp
            .asset_url()
            .starts_with("https://github.com/yt-dlp/yt-dlp/")
    );
}
