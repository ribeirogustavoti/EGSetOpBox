// SPDX-License-Identifier: GPL-3.0-only
// The arte add-on: Arte's catalog API (the pages, collections and the public token of Arte's
// own TV app) gives the rows and a series' episodes; its player API gives a programme's
// details and its HLS stream. A programme that Arte refuses for the viewer's country says so.

const API = "https://api.arte.tv/api/emac/v4/fr/";
const PLAYER = "https://api.arte.tv/api/player/v2/config/fr/";
const TOKEN = "YTEwZWE3M2UxMTVmYmRjZmE0YTdmNjA4ZTI2NDczZDU3YjdjYmVmMmRmNGFjOTM3M2RhNTM5ZjIxYmI3NTc1Zg";
const PAGES = #{ documentaries: "DOR", news: "ACT", newest: "MOST_RECENT" };
const MOST = 40;

fn get(url) {
    parse_json(http_get(url, #{
        "Accept": "application/vnd.api+json",
        "Authorization": "Bearer " + global::TOKEN,
    }))
}

// The player API refuses a request that carries the catalog's token.
fn player(id) {
    parse_json(http_get(global::PLAYER + id, #{})).data.attributes
}

fn catalog(id) {
    let code = global::PAGES[id];
    if code == () { throw #{ reason: "Arte has no catalog " + id }; }
    let page = get(global::API + "app/pages/" + code);
    let seen = #{};
    let titles = [];
    for zone in page.zones {
        let items = zone?.content?.data;
        if items == () { continue; }
        for item in items {
            let id = item.programId;
            if id == () || seen.contains(id) || item?.availability?.hasVideoStreams == false {
                continue;
            }
            seen[id] = true;
            titles.push(title(item));
            if titles.len() >= global::MOST { return titles; }
        }
    }
    titles
}

fn title(item) {
    let name = item.title;
    if item.subtitle != () && item.subtitle != "" { name += " – " + item.subtitle; }
    let series = item?.kind?.isCollection == true;
    #{ id: item.programId, name: name, poster: image(item?.mainImage?.url, "300x450"),
       kind: if series { "series" } else { "movie" } }
}

fn image(url, size) {
    if url == () { return (); }
    url.replace("__SIZE__", size);
    url
}

fn meta(id) {
    if id.starts_with("RC-") { return collection(id); }
    let found = player(id).metadata;
    let name = found.title;
    if found.subtitle != () && found.subtitle != "" { name += " – " + found.subtitle; }
    let seconds = found?.duration?.seconds;
    let picture = if found.images.is_empty() { () } else { found.images[0].url };
    #{ id: id, name: name, overview: found.description, background: picture,
       runtime_minutes: if seconds == () { () } else { seconds / 60 } }
}

fn collection(id) {
    let found = get(global::API + "tv/collections/" + id);
    let videos = [];
    let background = ();
    for zone in found.zones {
        if !zone.code.starts_with("collection_videos_") { continue; }
        for item in zone.content.data {
            let number = item?.episodeInfo?.episode ?? (videos.len() + 1);
            let name = if item.subtitle != () && item.subtitle != "" { item.subtitle } else { item.title };
            videos.push(#{ id: item.programId, name: name, episode: number,
                           season: item?.episodeInfo?.season ?? 1 });
            if background == () { background = image(item?.mainImage?.url, "1920x1080"); }
        }
    }
    #{ id: id, name: found.metadata.title, kind: "series", overview: found.metadata.description,
       background: background, videos: videos }
}

fn streams(id) {
    let attributes = player(id);
    let streams = [];
    for stream in attributes.streams {
        let version = if stream.versions.is_empty() { "" } else { stream.versions[0].label };
        streams.push(#{ url: stream.url, name: "Arte", title: version + " · " + stream.mainQuality.label });
    }
    if streams.is_empty() {
        let why = attributes?.error?.title ?? "Arte gives no stream for this programme";
        throw #{ reason: why };
    }
    streams
}

fn test() {
    let newest = catalog("newest");
    if newest.is_empty() { throw #{ reason: "Arte gave no newest programme" }; }
    streams(newest.filter(|t| t.kind == "movie")[0].id)[0].url
}
