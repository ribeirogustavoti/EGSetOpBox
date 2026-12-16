// SPDX-License-Identifier: GPL-3.0-only
//! Work that runs in the background while the TV interface goes on.

use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;

use crate::error::CoreError;

/// Running work that ends with a `T` or an error. Dropping it does not stop the work, only
/// its result is lost.
#[derive(Debug)]
pub struct Task<T> {
    receiver: Receiver<Result<T, CoreError>>,
}

impl<T: Send + 'static> Task<T> {
    /// Runs `work` on its own thread.
    pub(crate) fn start(work: impl FnOnce() -> Result<T, CoreError> + Send + 'static) -> Self {
        let (sender, receiver) = mpsc::channel();
        thread::spawn(move || {
            // The receiver is gone when nobody waits for the result any more.
            sender.send(work()).ok();
        });
        Self { receiver }
    }

    /// The result once the work has finished, without waiting; `None` while it runs.
    #[must_use]
    pub fn poll(&self) -> Option<Result<T, CoreError>> {
        match self.receiver.try_recv() {
            Ok(result) => Some(result),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => {
                Some(Err(CoreError::message("the work stopped without a result")))
            }
        }
    }
}
