// SPDX-License-Identifier: GPL-3.0-only
// The rtp add-on: reads a channel's page on RTP Play, which names its HLS stream, and gives
// that stream with a browser's User-Agent, since RTP's servers send nothing to mpv's own.

const PAGE = "https://www.rtp.pt/play/direto/";
const BROWSER = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0 Safari/537.36";

fn rtp_noticias() { channel("rtpnoticias") }
fn rtp_mundo() { channel("rtpmundo") }

fn channel(name) {
    let page = http_get(global::PAGE + name, #{ "User-Agent": global::BROWSER });
    let found = regex_captures(page, `(https://streaming-live\.rtp\.pt/[^"' ]+\.m3u8[^"' ]*)`);
    if found.is_empty() { throw #{ reason: "RTP Play gave no stream for this channel" }; }
    #{ url: found[1], user_agent: global::BROWSER, referer: "https://www.rtp.pt/" }
}
