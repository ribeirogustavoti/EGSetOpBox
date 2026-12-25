// SPDX-License-Identifier: GPL-3.0-only
// The rai add-on: RaiPlay's page of a live channel names its relinker address, and the
// relinker, asked for output 64, answers with XML whose content address is the HLS stream.

const DIRETTE = "https://www.raiplay.it/dirette/";

fn rai_news_24() { channel("rainews24") }

fn channel(name) {
    let page = parse_json(http_get(global::DIRETTE + name + ".json", #{}));
    let relinker = page?.video?.content_url;
    if relinker == () { throw #{ reason: "RaiPlay gave no relinker for this channel" }; }
    let xml = http_get(relinker + "&output=64", #{});
    let found = regex_captures(xml, `<url type="content">\s*<!\[CDATA\[(https://[^\]]+)\]\]>`);
    if found.is_empty() || found[1].contains("video_no_available") {
        throw #{ reason: "RAI gave no stream for this channel" };
    }
    found[1]
}
