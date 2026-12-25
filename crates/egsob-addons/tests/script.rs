// SPDX-License-Identifier: GPL-3.0-only
//! Add-on scripts and their limits (Chat Master D-287).

use std::fs;
use std::io;
use std::path::PathBuf;

use egsob_addons::{
    Account, AddonError, Context, ScriptCall, ScriptStream, StreamHeaders, run_resolve, run_script,
};

fn call(name: &str, script: &str, function: &str) -> io::Result<ScriptCall> {
    let folder = std::env::temp_dir().join(format!("egsob-script-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder)?;
    fs::write(folder.join("main.rhai"), script)?;
    Ok(ScriptCall {
        id: "test.script".to_owned(),
        folder,
        entry: "main.rhai".to_owned(),
        net_allow: Vec::new(),
        function: function.to_owned(),
    })
}

fn script_error(result: Result<ScriptStream, AddonError>) -> String {
    match result {
        Err(AddonError::Script(reason)) => reason,
        other => panic!("expected a script error, got {other:?}"),
    }
}

fn remove(folder: PathBuf) {
    fs::remove_dir_all(folder).ok();
}

#[test]
fn a_function_returns_a_url_or_a_youtube_channel() {
    let script = r#"
        fn live() { "https://example.org/" + "live.m3u8" }
        fn tube() { "yt:@example" }
    "#;
    let mut run = call("streams", script, "live").unwrap();
    assert_eq!(
        run_resolve(&run).unwrap(),
        ScriptStream::Url("https://example.org/live.m3u8".to_owned())
    );
    run.function = "tube".to_owned();
    assert_eq!(
        run_resolve(&run).unwrap(),
        ScriptStream::YouTube("@example".to_owned())
    );
    remove(run.folder);
}

#[test]
fn failures_name_the_function_or_the_file() {
    let run = call(
        "failures",
        "fn number() { 42 }\nfn boom() { throw \"no stream\" }",
        "number",
    )
    .unwrap();
    assert_eq!(script_error(run_resolve(&run)), "number returned no string");
    let boom = ScriptCall {
        function: "boom".to_owned(),
        ..run.clone()
    };
    assert!(script_error(run_resolve(&boom)).starts_with("boom: "));
    let missing = ScriptCall {
        function: "absent".to_owned(),
        ..run.clone()
    };
    assert!(script_error(run_resolve(&missing)).starts_with("absent: "));
    remove(run.folder);
}

#[test]
fn limits_eval_and_import_stop_a_script() {
    let script = "fn spin() { loop { } }\nfn grow() { let a = \"x\"; loop { a += a; } }";
    let mut run = call("limits", script, "spin").unwrap();
    assert_eq!(script_error(run_resolve(&run)), "spin: Too many operations");
    run.function = "grow".to_owned();
    assert_eq!(
        script_error(run_resolve(&run)),
        "grow: Length of string too large"
    );
    fs::write(run.folder.join("main.rhai"), "fn e() { eval(\"1\") }").unwrap();
    assert!(script_error(run_resolve(&run)).contains("'eval' is disabled"));
    fs::write(
        run.folder.join("main.rhai"),
        "import \"x\" as x;\nfn e() { 1 }",
    )
    .unwrap();
    assert!(script_error(run_resolve(&run)).contains("'import' is a reserved keyword"));
    remove(run.folder);
}

#[test]
fn the_entry_must_be_a_file_in_the_folder() {
    let run = call("entry", "fn f() { \"x\" }", "f").unwrap();
    let outside = ScriptCall {
        entry: "../main.rhai".to_owned(),
        ..run.clone()
    };
    assert!(matches!(run_resolve(&outside), Err(AddonError::Invalid(_))));
    remove(run.folder);
}

#[test]
fn http_reaches_only_https_hosts_in_net_allow() {
    let script = r#"
        fn plain() { http_get("http://example.org/") }
        fn other() { http_get("https://other.example/", #{ "Accept": "text/plain" }) }
        fn post() { http_post("https://other.example/", "body") }
    "#;
    let mut run = call("http", script, "plain").unwrap();
    run.net_allow = vec!["example.org".to_owned()];
    assert!(script_error(run_resolve(&run)).contains("only HTTPS is allowed"));
    run.function = "other".to_owned();
    assert!(script_error(run_resolve(&run)).contains("host other.example is not in net_allow"));
    run.function = "post".to_owned();
    assert!(script_error(run_resolve(&run)).contains("host other.example is not in net_allow"));
    remove(run.folder);
}

#[test]
fn json_regex_html_and_log_help_find_the_stream() {
    let script = r#"
        fn json() {
            let data = parse_json(`{"streams": [{"url": "https://a.example/1.m3u8"}]}`);
            log_info("found " + data.streams.len());
            data.streams[0].url
        }
        fn regex() {
            let page = "var src = 'https://b.example/live.m3u8?t=1';";
            if !regex_match(page, "src = '") { throw "no match" }
            let groups = regex_captures(page, "src = '([^?']+)(\\?t=\\d)?'");
            regex_replace(groups[1], "^https://b", "https://c")
        }
        fn html() {
            let page = `<ul><li><a class="s" href="https://d.example/x.m3u8">X</a></li></ul>`;
            let links = html_select(page, "a.s");
            log_warn("text " + links[0].text);
            links[0].attrs.href
        }
        fn bad_json() { parse_json("{") }
        fn bad_regex() { regex_match("x", "(") }
        fn bad_css() { html_select("<p></p>", "<<") }
    "#;
    let mut run = call("text", script, "json").unwrap();
    let url = |run: &ScriptCall| run_resolve(run).unwrap();
    assert_eq!(
        url(&run),
        ScriptStream::Url("https://a.example/1.m3u8".to_owned())
    );
    run.function = "regex".to_owned();
    assert_eq!(
        url(&run),
        ScriptStream::Url("https://c.example/live.m3u8".to_owned())
    );
    run.function = "html".to_owned();
    assert_eq!(
        url(&run),
        ScriptStream::Url("https://d.example/x.m3u8".to_owned())
    );
    for (function, message) in [
        ("bad_json", "parse_json: "),
        ("bad_regex", "regex: "),
        ("bad_css", "html_select: "),
    ] {
        run.function = function.to_owned();
        assert!(
            script_error(run_resolve(&run)).contains(message),
            "{function}"
        );
    }
    remove(run.folder);
}

#[test]
fn api_2_gives_the_account_the_device_and_the_last_session() {
    let script = r#"
        fn who() {
            let last = session();
            keep_session(last + "+");
            "https://h/" + username() + "/" + password() + "/" + device_id() + "/" + last
        }
    "#;
    let run = call("context", script, "who").unwrap();
    let context = Context {
        account: Account {
            username: "me".to_owned(),
            password: "pw".to_owned(),
        },
        device: "box".to_owned(),
        session: "s".to_owned(),
    };
    let resolved = run_script(&run, &context);
    let url = ScriptStream::Url("https://h/me/pw/box/s".to_owned());
    assert_eq!(resolved.stream.unwrap(), url);
    assert_eq!(resolved.session, "s+");
    assert_eq!(
        format!("{context:?} {:?}", context.account),
        "Context Account"
    );
    remove(run.folder);
}

#[test]
fn a_protected_stream_is_a_map_of_https_urls() {
    let script = r#"
        fn good() { #{ manifest: "https://h/a.mpd", licence: "https://h/wv" } }
        fn half() { #{ manifest: "https://h/a.mpd" } }
        fn plain() { #{ manifest: "http://h/a.mpd", licence: "https://h/wv" } }
    "#;
    let mut run = call("protected", script, "good").unwrap();
    let resolved = run_script(&run, &Context::default());
    let manifest = ScriptStream::Url("https://h/a.mpd".to_owned());
    assert_eq!(resolved.stream.unwrap(), manifest);
    assert_eq!(resolved.licence.as_deref(), Some("https://h/wv"));
    run.function = "half".to_owned();
    assert_eq!(
        script_error(run_resolve(&run)),
        "half: licence is not an HTTPS URL"
    );
    run.function = "plain".to_owned();
    assert_eq!(
        script_error(run_resolve(&run)),
        "plain: manifest is not an HTTPS URL"
    );
    remove(run.folder);
}

#[test]
fn a_stream_may_name_its_user_agent_and_referer() {
    let script = r#"
        fn both() { #{ url: "https://h/a.m3u8", user_agent: "Mozilla/5.0, X", referer: "https://h/" } }
        fn none() { #{ url: "https://h/a.m3u8" } }
        fn plain() { #{ url: "http://h/a.m3u8", user_agent: "Mozilla/5.0" } }
    "#;
    let mut run = call("headers", script, "both").unwrap();
    let resolved = run_script(&run, &Context::default());
    let stream = ScriptStream::Url("https://h/a.m3u8".to_owned());
    assert_eq!(resolved.stream.unwrap(), stream);
    assert_eq!(resolved.licence, None);
    let headers = StreamHeaders {
        user_agent: Some("Mozilla/5.0, X".to_owned()),
        referer: Some("https://h/".to_owned()),
    };
    assert_eq!(resolved.headers, headers);
    run.function = "none".to_owned();
    let resolved = run_script(&run, &Context::default());
    assert_eq!(resolved.stream.unwrap(), stream);
    assert_eq!(resolved.headers, StreamHeaders::default());
    run.function = "plain".to_owned();
    let resolved = run_script(&run, &Context::default());
    let Err(AddonError::Script(reason)) = resolved.stream else {
        panic!("expected a script error");
    };
    assert_eq!(reason, "plain: url is not an HTTPS URL");
    assert_eq!(resolved.headers, StreamHeaders::default());
    remove(run.folder);
}

#[test]
fn a_script_says_in_words_why_there_is_no_stream() {
    let script = r#"
        fn inner() { throw #{ reason: "Not now" } }
        fn later() { inner() }
        fn refused() { throw #{ reason: "Wrong password", refused: true } }
    "#;
    let mut run = call("told", script, "later").unwrap();
    for (function, words, locked) in [
        ("later", "Not now", false),
        ("refused", "Wrong password", true),
    ] {
        run.function = function.to_owned();
        let told = match run_resolve(&run) {
            Err(AddonError::Told { reason, refused }) => (reason, refused),
            other => panic!("{other:?}"),
        };
        assert_eq!(told, (words.to_owned(), locked));
    }
    remove(run.folder);
}

#[test]
fn errors_never_show_more_of_a_url_than_its_host() {
    let script = r#"
        fn plain() { http_get("http://h.example/a?token=SECRET") }
        fn send() { http_send(#{ url: "https://localhost:1/a?token=SECRET", form: #{ a: "b&c" } }) }
        fn get() { http_get("https://localhost:1/a?token=SECRET") }
        fn none() { http_send(#{}) }
    "#;
    let mut run = call("hosts", script, "plain").unwrap();
    run.net_allow = vec!["localhost".to_owned()];
    for function in ["plain", "send", "get", "none"] {
        run.function = function.to_owned();
        let error = script_error(run_resolve(&run));
        assert!(error.contains("http: "), "{error}");
        assert!(!error.contains("SECRET"), "{error}");
    }
    remove(run.folder);
}
