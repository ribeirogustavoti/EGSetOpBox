// SPDX-License-Identifier: GPL-3.0-only
//! Add-on scripts (Chat Master D-287): a channel's `resolve` function runs in a fresh Rhai
//! engine with limits that are always on, and returns the stream to play.

use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use rhai::{AST, Dynamic, Engine, EvalAltResult, FuncArgs, Map, Scope};

use self::context::SessionCell;
pub(crate) use self::licence::licence;
use crate::AddonError;

mod check;
mod context;
mod http;
mod licence;
mod text;

pub use check::check_script;
pub use context::{Account, Context};

/// Most operations one call may run.
const MAX_OPERATIONS: u64 = 1_000_000;
/// Deepest nesting of function calls.
const MAX_CALL_LEVELS: usize = 32;
/// Deepest expression at the top level and inside functions.
const MAX_EXPR_DEPTHS: (usize, usize) = (64, 32);
/// Longest string, in bytes (1 MiB).
const MAX_STRING_SIZE: usize = 1 << 20;
/// Most items in an array, and most properties in an object map.
const MAX_ITEMS: usize = 10_000;
/// Longest time one call may run.
const TIME_LIMIT: Duration = Duration::from_secs(15);
/// What a returned string starts with to name a video channel, e.g. `yt:@euronewspt`.
const YOUTUBE_PREFIX: &str = "yt:";

/// One run of an add-on's `resolve` function.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptCall {
    /// The add-on's id, used in its log lines.
    pub id: String,
    /// The add-on's folder.
    pub folder: PathBuf,
    /// The script file in `folder`, from `[script] entry`.
    pub entry: String,
    /// Hosts the script may reach, from `[script] net_allow`.
    pub net_allow: Vec<String>,
    /// The function to call, from the channel's `resolve`.
    pub function: String,
}

/// The stream a script returned.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScriptStream {
    /// A file path, or an HTTP, HLS or DASH URL, played as it is.
    Url(String),
    /// The live stream of a video channel, by its handle (returned as `yt:<handle>`).
    YouTube(String),
}

/// What the player sends with a stream, which the script returns as `#{ url, user_agent,
/// referer }` (Chat Master D-465): some services refuse mpv's own `User-Agent`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StreamHeaders {
    /// The `User-Agent` header, when the script names one.
    pub user_agent: Option<String>,
    /// The `Referer` header, when the script names one.
    pub referer: Option<String>,
}

/// What a run gave.
#[derive(Debug)]
pub struct Resolved {
    /// The stream, or why there is none.
    pub stream: Result<ScriptStream, AddonError>,
    /// The licence server of a DASH stream protected by Widevine, which the script returns as
    /// `#{ manifest, licence }`: a URL, or one line of JSON (Chat Master D-476).
    pub licence: Option<String>,
    /// The headers to send with the stream.
    pub headers: StreamHeaders,
    /// What the script wants to find again at its next run, e.g. a service's session; it is
    /// a secret.
    pub session: String,
}

/// Runs `call.function` of the add-on's script with no arguments and returns its stream:
/// a string, `yt:<handle>` for a video channel or a URL otherwise.
///
/// # Errors
///
/// [`AddonError::Invalid`] when the entry is not a file name in the add-on's folder,
/// [`AddonError::Io`] when the script cannot be read, [`AddonError::Script`] when it does
/// not compile, breaks a limit, raises an error, or returns no string.
pub fn run_resolve(call: &ScriptCall) -> Result<ScriptStream, AddonError> {
    run_script(call, &Context::default()).stream
}

/// Like [`run_resolve`], for a box and an account described by `context`.
#[must_use]
pub fn run_script(call: &ScriptCall, context: &Context) -> Resolved {
    let session = context.session_cell();
    let returned = run(call, context, &session, ());
    let (stream, licence, headers) = match returned.and_then(|v| stream(&call.function, v)) {
        Ok(Returned {
            stream,
            licence,
            headers,
        }) => (Ok(stream), licence, headers),
        Err(error) => (Err(error), None, StreamHeaders::default()),
    };
    Resolved {
        stream,
        licence,
        headers,
        session: session.take(),
    }
}

/// What the script's function returns.
/// Runs `call.function` with `args` and gives what it returned (an API 3 catalog's call,
/// Chat Master D-470).
pub(crate) fn run_with(
    call: &ScriptCall,
    context: &Context,
    args: impl FuncArgs,
) -> Result<Dynamic, AddonError> {
    run(call, context, &context.session_cell(), args)
}

/// Like [`run_with`]; what the script keeps becomes `context`'s session, for the next run
/// (an API 3 catalog's streams with an account, Chat Master D-476).
pub(crate) fn run_keeping(
    call: &ScriptCall,
    context: &mut Context,
    args: impl FuncArgs,
) -> Result<Dynamic, AddonError> {
    let session = context.session_cell();
    let returned = run(call, context, &session, args);
    context.session = session.take();
    returned
}

/// Runs `call.function` with `args`, in a fresh engine with the add-on's context.
fn run(
    call: &ScriptCall,
    context: &Context,
    session: &SessionCell,
    args: impl FuncArgs,
) -> Result<Dynamic, AddonError> {
    let text = source(call)?;
    let mut engine = engine(call, Instant::now());
    context::register(&mut engine, context, session);
    let ast: AST = engine
        .compile(text)
        .map_err(|error| AddonError::Script(format!("{}: {error}", call.entry)))?;
    engine
        .call_fn(&mut Scope::new(), &ast, &call.function, args)
        .map_err(|error| failure(&call.function, &error))
}

/// The text of the script, whose entry must be a file name in the add-on's folder.
fn source(call: &ScriptCall) -> Result<String, AddonError> {
    if call.entry.is_empty() || call.entry.contains('/') || call.entry == ".." {
        return Err(AddonError::Invalid(format!(
            "script entry \"{}\" is not a file name",
            call.entry
        )));
    }
    let path = call.folder.join(&call.entry);
    fs::read_to_string(&path).map_err(|source| AddonError::Io { path, source })
}

/// A fresh engine with every limit set and the host API for `call`; `eval` and `import`
/// are disabled and `print` and `debug` write nothing.
fn engine(call: &ScriptCall, started: Instant) -> Engine {
    let mut engine = Engine::new();
    engine.set_max_operations(MAX_OPERATIONS);
    engine.set_max_call_levels(MAX_CALL_LEVELS);
    engine.set_max_expr_depths(MAX_EXPR_DEPTHS.0, MAX_EXPR_DEPTHS.1);
    engine.set_max_string_size(MAX_STRING_SIZE);
    engine.set_max_array_size(MAX_ITEMS);
    engine.set_max_map_size(MAX_ITEMS);
    engine.disable_symbol("eval");
    engine.disable_symbol("import");
    engine.on_print(|_| {});
    engine.on_debug(|_, _, _| {});
    engine.on_progress(move |_| {
        (started.elapsed() > TIME_LIMIT).then(|| Dynamic::from("the 15 s time limit"))
    });
    http::register(&mut engine, &call.net_allow);
    text::register(&mut engine, &call.id);
    engine
}

/// Why `function` failed: the words that the script threw as `#{ reason, refused }`, or the
/// error.
fn failure(function: &str, error: &EvalAltResult) -> AddonError {
    if let EvalAltResult::ErrorInFunctionCall(_, _, inner, _) = error {
        return failure(function, inner);
    }
    if let EvalAltResult::ErrorRuntime(value, _) = error
        && let Some(told) = value.read_lock::<Map>()
        && let Some(reason) = told.get("reason")
    {
        return AddonError::Told {
            reason: reason.to_string(),
            refused: told.get("refused").is_some_and(|v| v.as_bool() == Ok(true)),
        };
    }
    AddonError::Script(format!("{function}: {error}"))
}

/// What a script's function returned.
struct Returned {
    stream: ScriptStream,
    licence: Option<String>,
    headers: StreamHeaders,
}

/// The stream named by `value`, which `function` returned: a string, `#{ manifest, licence }`
/// for a protected stream or `#{ url, user_agent, referer }`.
fn stream(function: &str, value: Dynamic) -> Result<Returned, AddonError> {
    if let Some(map) = value.read_lock::<Map>() {
        let url = |name: &str| {
            (map.get(name).map(ToString::to_string))
                .filter(|url| url.starts_with("https://"))
                .ok_or_else(|| {
                    AddonError::Script(format!("{function}: {name} is not an HTTPS URL"))
                })
        };
        if map.contains_key("url") {
            let text = |name: &str| map.get(name).map(ToString::to_string);
            let headers = StreamHeaders {
                user_agent: text("user_agent"),
                referer: text("referer"),
            };
            let stream = ScriptStream::Url(url("url")?);
            return Ok(Returned {
                stream,
                licence: None,
                headers,
            });
        }
        let stream = ScriptStream::Url(url("manifest")?);
        let given = map.get("licence").cloned().unwrap_or_default();
        let licence = Some(licence(function, &given)?);
        return Ok(Returned {
            stream,
            licence,
            headers: StreamHeaders::default(),
        });
    }
    let Ok(text) = value.into_string() else {
        return Err(AddonError::Script(format!("{function} returned no string")));
    };
    let stream = match text.strip_prefix(YOUTUBE_PREFIX) {
        Some(handle) => ScriptStream::YouTube(handle.to_owned()),
        None => ScriptStream::Url(text),
    };
    Ok(Returned {
        stream,
        licence: None,
        headers: StreamHeaders::default(),
    })
}
