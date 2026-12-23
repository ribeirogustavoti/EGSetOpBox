// SPDX-License-Identifier: GPL-3.0-only
//! The speakers `BlueZ` knows on the default adapter: those paired, and those found by a
//! search. `BlueZ`'s calls are asynchronous; each one runs here on a small runtime of its own,
//! so the rest of the box calls them as plain functions.

#[cfg(test)]
mod tests;

use std::collections::HashSet;
use std::time::Duration;

use bluer::agent::{Agent, AgentHandle};
use bluer::{Adapter, Device, Session, Uuid};
use futures::StreamExt;
use tokio::runtime::{Builder, Runtime};

use crate::BluetoothError;

/// The service a speaker offers: A2DP audio sink.
const AUDIO_SINK: Uuid = Uuid::from_u128(0x0000_110b_0000_1000_8000_0080_5f9b_34fb);

/// The major device class of audio and video devices.
const AUDIO_CLASS: u32 = 0x04;

/// A speaker, headphones or another audio device.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Speaker {
    /// Its address, e.g. `AA:BB:CC:DD:EE:FF`.
    pub address: String,
    /// Its name, or its address when it has none.
    pub name: String,
    /// Whether it is paired with the box.
    pub paired: bool,
    /// Whether it is connected now.
    pub connected: bool,
}

/// The default Bluetooth adapter, through `BlueZ`.
pub struct Bluetooth {
    runtime: Runtime,
    // Kept for the adapter's lifetime.
    _session: Session,
    // Answers pairing requests with "just works", as a speaker has no keys; kept while open.
    _agent: AgentHandle,
    pub(crate) adapter: Adapter,
}

impl Bluetooth {
    /// Opens the default adapter, turns it on and answers its pairing requests.
    ///
    /// # Errors
    ///
    /// [`BluetoothError`] when `BlueZ` does not run, there is no adapter, or it cannot be
    /// turned on.
    pub fn open() -> Result<Self, BluetoothError> {
        let runtime = (Builder::new_current_thread().enable_all().build())
            .map_err(|error| BluetoothError::new("start", error))?;
        let (session, agent, adapter) = runtime
            .block_on(async {
                let session = Session::new().await?;
                let adapter = session.default_adapter().await?;
                adapter.set_powered(true).await?;
                let agent = Agent {
                    request_default: true,
                    ..Agent::default()
                };
                let agent = session.register_agent(agent).await?;
                Ok::<_, bluer::Error>((session, agent, adapter))
            })
            .map_err(|error| BluetoothError::new("open", error))?;
        Ok(Self {
            runtime,
            _session: session,
            _agent: agent,
            adapter,
        })
    }

    /// The speakers `BlueZ` knows: paired ones and those found by the last search.
    ///
    /// # Errors
    ///
    /// [`BluetoothError`] when `BlueZ` cannot list them.
    pub fn speakers(&self) -> Result<Vec<Speaker>, BluetoothError> {
        self.block_on("list", async {
            let mut speakers = Vec::new();
            for address in self.adapter.device_addresses().await? {
                if let Some(speaker) = speaker(&self.adapter.device(address)?).await? {
                    speakers.push(speaker);
                }
            }
            speakers.sort_by_key(|s| (!s.connected, !s.paired, s.name.to_lowercase()));
            Ok(speakers)
        })
    }

    /// Searches for `time`, then lists the speakers as [`Bluetooth::speakers`] does.
    ///
    /// # Errors
    ///
    /// [`BluetoothError`] when `BlueZ` cannot search or list.
    pub fn search(&self, time: Duration) -> Result<Vec<Speaker>, BluetoothError> {
        self.block_on("search", async {
            let events = self.adapter.discover_devices().await?;
            let found = events.take_until(tokio::time::sleep(time));
            found.for_each(|_| async {}).await;
            Ok(())
        })?;
        self.speakers()
    }

    /// Runs `work` on the runtime; its error names `what`.
    pub(crate) fn block_on<T>(
        &self,
        what: &str,
        work: impl Future<Output = bluer::Result<T>>,
    ) -> Result<T, BluetoothError> {
        self.runtime
            .block_on(work)
            .map_err(|error| BluetoothError::new(what, error))
    }
}

/// `device` as a speaker; `None` when it is not an audio device.
async fn speaker(device: &Device) -> bluer::Result<Option<Speaker>> {
    let uuids = device.uuids().await?.unwrap_or_default();
    let audio = is_audio(
        device.icon().await?.as_deref(),
        &uuids,
        device.class().await?,
    );
    if !audio {
        return Ok(None);
    }
    let address = device.address().to_string();
    Ok(Some(Speaker {
        name: device.alias().await.ok().unwrap_or_else(|| address.clone()),
        address,
        paired: device.is_paired().await?,
        connected: device.is_connected().await?,
    }))
}

/// Whether a device is one to play sound on: `BlueZ`'s icon says audio, it offers an audio
/// sink, or its class is audio and video.
pub(crate) fn is_audio(icon: Option<&str>, uuids: &HashSet<Uuid>, class: Option<u32>) -> bool {
    icon.is_some_and(|icon| icon.starts_with("audio-"))
        || uuids.contains(&AUDIO_SINK)
        || class.is_some_and(|class| (class >> 8) & 0x1f == AUDIO_CLASS)
}
