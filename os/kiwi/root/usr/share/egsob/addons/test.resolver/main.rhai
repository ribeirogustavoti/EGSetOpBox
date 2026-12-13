// SPDX-License-Identifier: GPL-3.0-only
// The test.resolver add-on (Chat Master D-287): reads stream.json from the repository's
// main branch and returns the URL it holds.

fn resolve_live() {
    let json = http_get("https://raw.githubusercontent.com/ribeirogustavoti/EGSetOpBox/main/os/kiwi/root/usr/share/egsob/addons/test.resolver/stream.json");
    let stream = parse_json(json);
    log_info("stream " + stream.url);
    stream.url
}
