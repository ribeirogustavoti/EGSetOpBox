// SPDX-License-Identifier: GPL-3.0-only
// The brasilparalelo add-on: Brasil Paralelo's GraphQL API, as its TV app uses it. Rows come
// from the TV app's pages without an account; a title's details from its playlist; its stream
// is a DASH manifest protected by Widevine, whose licence the same API gives with the account's
// token (Chat Master D-475, D-476). Nothing here writes the account or a token to the log.

const API = "https://hermes.brasilparalelo.com.br/api";
const IMAGES = "https://res.cloudinary.com/hvzbb2hdx/image/upload/";
// Each row: the TV app's page and the carousel on it.
const ROWS = #{
    launches: ["home", "lancamentos"],
    epics: ["producoes", "comece-por-aqui-epicos-bp"],
    essentials: ["home", "essenciais-bp"],
    truth: ["home", "buscando-a-verdade"],
};

fn ask(query, variables, token) {
    let headers = #{ "Content-Type": "application/json", "BP-CLIENT-ID": "web" };
    if token != "" { headers["authorization"] = token; }
    let body = #{ query: query, variables: variables }.to_json();
    let answer = parse_json(http_post(global::API, body, headers));
    if answer?.errors != () && answer?.data == () {
        throw #{ reason: "Brasil Paralelo did not answer as expected; try again later" };
    }
    answer.data
}

// The account's token: the one kept, or a new login.
fn token() {
    let kept = session();
    if kept != "" { return kept; }
    if username() == "" || password() == "" {
        throw #{ reason: "Add your Brasil Paralelo account in Settings" };
    }
    let login = ask(`mutation($i: login_input) { login(input: $i) {
        __typename ... on auth { token } ... on error { code message } } }`,
        #{ i: #{ email: username(), password: password() } }, "").login;
    if login.__typename != "auth" {
        // `refused` stops the box from trying again until the account is typed again.
        throw #{ reason: "Brasil Paralelo refused the e-mail or password; type them again in Settings",
                 refused: true };
    }
    keep_session(login.token);
    login.token
}

fn live() {
    let lives = ask("{ lives { status name mux_playback_url } }", #{}, token()).lives;
    for found in lives {
        if found.status == "active" && found.mux_playback_url != () { return found.mux_playback_url; }
    }
    throw #{ reason: "Brasil Paralelo has no live broadcast now" };
}

fn catalog(id) {
    let row = global::ROWS[id];
    if row == () { throw #{ reason: "Brasil Paralelo has no catalog " + id }; }
    let page = ask(`query($s: String) { tv_app_list_page(slug: $s) { components {
        ... on tv_app_carousel { id items { thumbnail { image }
            event { ... on tv_app_go_to_playlist_detail { slug } } } } } } }`,
        #{ s: row[0] }, "").tv_app_list_page;
    let cards = [];
    for component in page.components {
        if component?.id != row[1] { continue; }
        for item in component.items {
            if item?.event?.slug != () { cards.push(item); }
        }
    }
    let names = names_of(cards.map(|card| card.event.slug));
    cards.map(|card| #{ id: card.event.slug, name: names[card.event.slug] ?? card.event.slug,
                        poster: image(card?.thumbnail?.image, "w_300"), kind: "movie" })
}

// The rows' cards have no names: one request asks for all their playlists' names.
fn names_of(slugs) {
    if slugs.is_empty() { return #{}; }
    let fields = [];
    let variables = #{};
    let kinds = [];
    for i in 0..slugs.len() {
        kinds.push("$s" + i + ": String");
        fields.push("t" + i + ": playlist(slug: $s" + i + ") { name }");
        variables["s" + i] = slugs[i];
    }
    let found = ask("query(" + kinds.reduce(|a, b| a + ", " + b) + ") { "
        + fields.reduce(|a, b| a + " " + b) + " }", variables, "");
    let names = #{};
    for i in 0..slugs.len() {
        let name = found["t" + i]?.name;
        if name != () { names[slugs[i]] = name; }
    }
    names
}

fn image(path, size) {
    if path == () { return (); }
    global::IMAGES + size + "/" + path
}

fn playlist(slug) {
    ask(`query($s: String) { playlist(slug: $s) { name description release_date
        dvd { image } hero { image } medias { id name duration } } }`, #{ s: slug }, "").playlist
}

fn meta(id) {
    let found = playlist(id);
    let medias = found?.medias ?? [];
    let year = if found.release_date == () { () } else { parse_int(found.release_date.sub_string(0, 4)) };
    let details = #{ id: id, name: found.name, overview: found.description, year: year,
                     background: image(found?.hero?.image, "w_1920"), poster: image(found?.dvd?.image, "w_300") };
    if medias.len() == 1 {
        details.kind = "movie";
        details.runtime_minutes = (medias[0].duration / 60.0).to_int();
        return details;
    }
    details.kind = "series";
    details.videos = [];
    for media in medias {
        details.videos.push(#{ id: id + "/" + media.id, name: media.name, season: 1,
                               episode: details.videos.len() + 1 });
    }
    details
}

// `id` is a film's slug, or `<slug>/<media id>` for an episode.
fn streams(id) {
    let parts = id.split("/");
    let slug = parts[0];
    let media = if parts.len() > 1 { parts[1] } else { playlist(slug).medias[0].id };
    let token = token();
    let found = ask(`query($m: String, $p: String) { media(media_id: $m, playlistslug: $p) {
        allowed manifest(type: "mpd") { url drm { technology } } } }`,
        #{ m: media, p: slug }, token).media;
    let url = found?.manifest?.url;
    if url == () || found.allowed != true {
        throw #{ reason: "Your Brasil Paralelo plan does not include this title" };
    }
    let query = `{ drm_license_v_2(drm_type: "widevine", license_challenge: "{challenge}", media_id: "`
        + media + `") { ... on license { license } ... on error { message } } }`;
    [#{ url: url, name: "Brasil Paralelo", title: "Português · 1080p",
        licence: #{ url: global::API, answer: "data.drm_license_v_2.license",
                    headers: #{ authorization: token, "BP-CLIENT-ID": "web" },
                    body: #{ query: query }.to_json() } }]
}

// Without an account: the first row has titles, and the first one has details.
fn test() {
    let titles = catalog("launches");
    if titles.is_empty() { throw #{ reason: "Brasil Paralelo gave no titles" }; }
    meta(titles[0].id);
    titles[0].poster
}
