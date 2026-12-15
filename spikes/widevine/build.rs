// SPDX-License-Identifier: GPL-3.0-only
fn main() {
    cc::Build::new()
        .cpp(true)
        .std("c++17")
        .include("vendor")
        .file("src/shim.cc")
        .compile("wvshim");
    println!("cargo:rerun-if-changed=src/shim.cc");
}
