// SPDX-License-Identifier: GPL-3.0-only
// The rtbf.auvio add-on: logs in to RTBF Auvio as its web page does and returns a channel's
// manifest and licence server. The session is kept for the next channel. Nothing here writes
// the account, a token or a link to the log.

const GIGYA = "https://accounts.eu1.gigya.com/";
// The public key of Auvio's web page.
const SITE = "4_Ml_fJ47GnBAW6FrPzMxh0w";
const PAGE = "https://auvio.rtbf.be/";
const API = "https://exposure.api.redbee.live/v2/customer/RTBF/businessunit/Auvio/";

fn la_une() { channel("LaUne-DRM_6BA97Bb") }
fn tipik() { channel("Tipik-DRM_6BA97Bb") }
fn la_trois() { channel("LaTrois-DRM_6BA97Bb") }

fn channel(asset) {
    let kept = session();
    if kept != "" {
        let answer = play(asset, kept);
        if answer.status != 401 { return stream(answer); }
    }
    let fresh = if username() == "" || password() == "" { visitor() } else { member() };
    keep_session(fresh);
    stream(play(asset, fresh))
}

fn play(asset, token) {
    http_send(#{
        url: global::API + "entitlement/" + asset + "/play",
        headers: #{ "Authorization": "Bearer " + token }
    })
}

// The DASH stream of an answer, or why there is none.
fn stream(answer) {
    if answer.status >= 500 { throw #{ reason: "RTBF Auvio does not answer; try again later" }; }
    let data = parse_json(answer.body);
    if answer.status != 200 { throw #{ reason: refusal(data.message) }; }
    for format in data.formats {
        if format.format == "DASH" && "com.widevine.alpha" in format.drm {
            return #{
                manifest: format.mediaLocator,
                licence: format.drm["com.widevine.alpha"].licenseServerUrl
            };
        }
    }
    throw #{ reason: "RTBF Auvio gave no stream that this box plays" };
}

fn refusal(code) {
    switch code {
        "NOT_ENTITLED" if username() == "" || password() == "" =>
            "Add your RTBF Auvio account in Settings",
        "NOT_ENTITLED" => "Your RTBF Auvio account cannot watch this programme",
        "GEO_BLOCKED" => "RTBF does not show this programme in your country",
        "CONCURRENT_STREAMS_LIMIT_REACHED" | "DEVICE_LIMIT_EXCEEDED" =>
            "Your RTBF Auvio account is in use on too many devices",
        "NOT_AVAILABLE" | "NOT_ENABLED" => "RTBF does not show this programme on Auvio",
        _ => "RTBF Auvio refused the channel (" + code + ")"
    }
}

// A session without an account: RTBF lets visitors watch some channels.
fn visitor() { open_session("auth/anonymous", #{}) }

// A session with the account.
fn member() {
    let web = #{ "Origin": "https://auvio.rtbf.be", "Referer": global::PAGE };
    // Sets the cookies that the next two calls need.
    http_send(#{
        url: global::GIGYA + "accounts.webSdkBootstrap?format=json&sdk=js_latest&apiKey="
            + global::SITE + "&pageURL=https%3A%2F%2Fauvio.rtbf.be%2F",
        headers: web
    });
    let login = gigya("accounts.login", web, #{
        loginID: username(), password: password(), targetEnv: "jssdk", sessionExpiration: "3600"
    });
    if login.errorCode != 0 { throw refused_login(login.errorCode); }
    let identity = gigya("accounts.getJWT", web, #{ login_token: login.sessionInfo.login_token });
    if identity.errorCode != 0 {
        throw #{ reason: "RTBF's login failed (" + identity.errorCode + "); try again later" };
    }
    open_session("auth/gigyaLogin", #{ jwt: identity.id_token })
}

fn gigya(method, headers, fields) {
    let form = fields + #{
        apiKey: global::SITE, format: "json", sdk: "js_latest", authMode: "cookie",
        pageURL: global::PAGE
    };
    let answer = http_send(#{ url: global::GIGYA + method, headers: headers, form: form });
    if answer.status != 200 { throw #{ reason: "RTBF's login does not answer; try again later" }; }
    parse_json(answer.body)
}

// `refused` stops the box from trying again: RTBF locks an account after repeated refusals.
fn refused_login(code) {
    if code >= 500000 {
        return #{ reason: "RTBF's login does not answer; try again later" };
    }
    let reason = switch code {
        403042 => "RTBF refused the e-mail or password; type them again in Settings",
        403120 => "RTBF has locked your account for a while; later, type it again in Settings",
        _ => "RTBF refused the account (" + code + "); type it again in Settings"
    };
    #{ reason: reason, refused: true }
}

fn open_session(path, body) {
    body.deviceId = device_id();
    body.device = #{ deviceId: device_id(), name: "EGSetOpBox", type: "WEB" };
    let answer = http_send(#{
        url: global::API + path,
        headers: #{ "Content-Type": "application/json" },
        body: body.to_json()
    });
    if answer.status != 200 {
        throw #{ reason: "RTBF Auvio did not open a session; try again later" };
    }
    parse_json(answer.body).sessionToken
}
