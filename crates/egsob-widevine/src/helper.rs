// SPDX-License-Identifier: GPL-3.0-only
//! The helper process: it holds Google's module, so a crash in it does not stop the TV
//! interface (Chat Master D-352, D-354). It reads commands and writes answers, one per line,
//! their fields separated by tabs:
//!
//! - `play`, manifest URL, licence server URL → `streams`, video URL, audio URL
//! - `level`, the box's log level → no answer (Chat Master D-434)
//! - any failure → `error`, reason

use std::fs::File;
use std::io::{BufRead, ErrorKind, Read, Write};
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use crate::WidevineError;
use crate::dash::choose_streams;
use crate::fetch::Fetcher;
use crate::licence::Licences;
use crate::live::{Live, is_live};
use crate::module::Module;
use crate::server;
use crate::track::Track;

/// The stream that is open; its id is in its URLs, so only who asked for it finds it.
struct Title {
    id: String,
    source: Source,
}

/// What is open: a film or a live stream.
#[derive(Clone)]
enum Source {
    Film(Arc<[Track; 2]>),
    Live(Arc<Live>),
}

/// What the commands and the server share.
struct Helper {
    fetcher: Fetcher,
    licences: Arc<Licences>,
    title: Mutex<Option<Title>>,
}

/// Runs the helper with the module at `path`: answers the commands of `input` on `output`
/// until `input` ends. The `level` command is left aside.
///
/// # Errors
///
/// As [`run_with`].
pub fn run(path: &Path, input: impl BufRead, output: impl Write) -> Result<(), WidevineError> {
    run_with(path, input, output, |_| {})
}

/// Like [`run`]; `on_level` gets the level of each `level` command.
///
/// # Errors
///
/// [`WidevineError::Module`] when the module does not start, [`WidevineError::Io`] when the
/// server cannot start or `output` is closed.
pub fn run_with(
    path: &Path,
    input: impl BufRead,
    mut output: impl Write,
    on_level: impl Fn(&str),
) -> Result<(), WidevineError> {
    let fetcher = Fetcher::default();
    let helper = Arc::new(Helper {
        licences: Licences::start(Module::open(path)?, fetcher.clone()),
        fetcher,
        title: Mutex::default(),
    });
    let streams = Arc::clone(&helper);
    let port = server::start(move |path: &str| {
        let (source, video) = streams.find(path)?;
        let (helper, path) = (Arc::clone(&streams), path.to_owned());
        Some(move |out: &mut dyn Write| {
            let (fetcher, module) = (&helper.fetcher, helper.licences.module());
            let result = match source {
                Source::Film(tracks) => tracks[usize::from(!video)].write(fetcher, module, out),
                Source::Live(live) => live.write(fetcher, module, video, out),
            };
            // Opening another stream takes this one's licence away: that is no failure.
            result.map_err(|error| match helper.find(&path) {
                Some(_) => error,
                None => WidevineError::Io(ErrorKind::ConnectionAborted.into()),
            })
        })
    })?;
    for line in input.lines() {
        let fields = line?;
        let answer = match fields.split('\t').collect::<Vec<_>>()[..] {
            ["play", manifest, licence] => helper.play(manifest, licence),
            ["level", level] => {
                on_level(level);
                continue;
            }
            _ => Err(WidevineError::Manifest("unknown command".to_owned())),
        };
        match answer {
            Ok(id) => {
                let url = format!("http://127.0.0.1:{port}/{id}");
                writeln!(output, "streams\t{url}/video\t{url}/audio")?;
            }
            Err(error) => writeln!(output, "error\t{}", one_line(&error.to_string()))?,
        }
        output.flush()?;
    }
    Ok(())
}

impl Helper {
    /// Opens the stream of `manifest` with licences from `licence`; returns its id.
    fn play(&self, manifest: &str, licence: &str) -> Result<String, WidevineError> {
        let text = self.fetcher.text(manifest)?;
        let source = if is_live(&text) {
            let live = Live::open(&self.fetcher, manifest, &text)?;
            *self.title() = None;
            self.licences.acquire(licence, &live.boxes()?)?;
            Source::Live(Arc::new(live))
        } else {
            let streams = choose_streams(&text, manifest)?;
            let video = Track::open(&self.fetcher, &streams.video, true)?;
            let audio = Track::open(&self.fetcher, &streams.audio, false)?;
            *self.title() = None;
            // A clear track needs no licence; a film with none plays without one.
            let boxes = ([&video, &audio].into_iter())
                .filter(|track| !track.is_clear())
                .map(Track::pssh)
                .collect::<Result<Vec<_>, _>>()?;
            if !boxes.is_empty() {
                self.licences.acquire(licence, &boxes)?;
            }
            Source::Film(Arc::new([video, audio]))
        };
        let id = new_id()?;
        *self.title() = Some(Title {
            id: id.clone(),
            source,
        });
        Ok(id)
    }

    /// What is at `/<id>/video` or `/<id>/audio`, and whether it is the video.
    fn find(&self, path: &str) -> Option<(Source, bool)> {
        let (id, kind) = path.strip_prefix('/')?.split_once('/')?;
        let title = self.title();
        let title = title.as_ref().filter(|title| title.id == id)?;
        match kind {
            "video" => Some((title.source.clone(), true)),
            "audio" => Some((title.source.clone(), false)),
            _ => None,
        }
    }

    fn title(&self) -> MutexGuard<'_, Option<Title>> {
        self.title.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// An id that cannot be guessed: 16 random bytes in hexadecimal.
fn new_id() -> Result<String, WidevineError> {
    let mut bytes = [0; 16];
    File::open("/dev/urandom")?.read_exact(&mut bytes)?;
    Ok(format!("{:032x}", u128::from_be_bytes(bytes)))
}

/// `text` without line ends and tabs.
fn one_line(text: &str) -> String {
    text.replace(['\n', '\r', '\t'], " ")
}
