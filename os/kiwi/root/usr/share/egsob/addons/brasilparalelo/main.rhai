// SPDX-License-Identifier: GPL-3.0-only
// The brasilparalelo add-on: Brasil Paralelo's GraphQL API, as its TV app uses it. Rows come
// from the TV app's pages without an account; the live broadcast needs the account's token
// (Chat Master D-475). Nothing here writes the account or a token to the log.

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

// Without an account: the first row has titles.
fn test() {
    let titles = catalog("launches");
    if titles.is_empty() { throw #{ reason: "Brasil Paralelo gave no titles" }; }
    titles[0].poster
}
