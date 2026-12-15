// SPDX-License-Identifier: GPL-3.0-only
//! Builds the C++ side that hosts Google's Widevine module (Chat Master D-354).

fn main() {
    println!("cargo:rerun-if-changed=src/host.h");
    println!("cargo:rerun-if-changed=src/module.cc");
    println!("cargo:rerun-if-changed=vendor");
    cc::Build::new()
        .cpp(true)
        .std("c++17")
        .include("src")
        .include("vendor")
        .file("src/module.cc")
        .warnings_into_errors(true)
        .compile("egsob_widevine");
}
