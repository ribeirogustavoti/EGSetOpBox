// SPDX-License-Identifier: GPL-3.0-only
//! The scripts' text functions (Chat Master D-46, D-287): `parse_json(text)`,
//! `regex_match(text, pattern)`, `regex_captures(text, pattern)`,
//! `regex_replace(text, pattern, replacement)`, `html_select(html, css)`, and
//! `log_info(message)` and `log_warn(message)`, which write `add-on <id>: <message>`.

use regex::Regex;
use rhai::{Array, Dynamic, Engine, EvalAltResult, Map};
use scraper::{Html, Selector};

type ScriptResult<T> = Result<T, Box<EvalAltResult>>;

/// Adds the text functions to `engine`; the log functions name the add-on `id`.
pub(crate) fn register(engine: &mut Engine, id: &str) {
    engine.register_fn("parse_json", parse_json);
    engine.register_fn("regex_match", |text: &str, pattern: &str| {
        regex(pattern).map(|regex| regex.is_match(text))
    });
    engine.register_fn("regex_captures", regex_captures);
    engine.register_fn(
        "regex_replace",
        |text: &str, pattern: &str, replacement: &str| {
            regex(pattern).map(|regex| regex.replace_all(text, replacement).into_owned())
        },
    );
    engine.register_fn("html_select", html_select);
    let info_id = id.to_owned();
    engine.register_fn("log_info", move |message: &str| {
        tracing::info!("add-on {info_id}: {message}");
    });
    let warn_id = id.to_owned();
    engine.register_fn("log_warn", move |message: &str| {
        tracing::warn!("add-on {warn_id}: {message}");
    });
}

/// The JSON value in `text`: objects become maps, arrays arrays.
fn parse_json(text: &str) -> ScriptResult<Dynamic> {
    let value: serde_json::Value =
        serde_json::from_str(text).map_err(|error| format!("parse_json: {error}"))?;
    rhai::serde::to_dynamic(value)
}

fn regex(pattern: &str) -> ScriptResult<Regex> {
    Regex::new(pattern).map_err(|error| format!("regex: {error}").into())
}

/// The groups of the first match, the whole match first and `""` for a group that did not
/// take part; empty when nothing matches.
fn regex_captures(text: &str, pattern: &str) -> ScriptResult<Array> {
    let regex = regex(pattern)?;
    Ok(regex.captures(text).map_or_else(Array::new, |captures| {
        captures
            .iter()
            .map(|group| Dynamic::from(group.map_or("", |m| m.as_str()).to_owned()))
            .collect()
    }))
}

/// The elements of `html` that match `css`, each as `#{ text, html, attrs }`.
fn html_select(html: &str, css: &str) -> ScriptResult<Array> {
    let selector = Selector::parse(css).map_err(|error| format!("html_select: {error}"))?;
    let document = Html::parse_document(html);
    Ok(document
        .select(&selector)
        .map(|element| {
            let attrs: Map = element
                .value()
                .attrs()
                .map(|(name, value)| (name.into(), Dynamic::from(value.to_owned())))
                .collect();
            let mut item = Map::new();
            item.insert("text".into(), element.text().collect::<String>().into());
            item.insert("html".into(), element.html().into());
            item.insert("attrs".into(), attrs.into());
            Dynamic::from(item)
        })
        .collect())
}
