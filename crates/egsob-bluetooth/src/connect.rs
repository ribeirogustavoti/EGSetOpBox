// SPDX-License-Identifier: GPL-3.0-only
//! A speaker paired, trusted and connected; disconnected; or forgotten.

use bluer::{Address, Device};

use crate::{Bluetooth, BluetoothError};

impl Bluetooth {
    /// Pairs the speaker at `address` if it is not paired yet, trusts it so that it can
    /// connect again by itself, and connects it.
    ///
    /// # Errors
    ///
    /// [`BluetoothError`] when `address` is not one, or pairing or connecting fails.
    pub fn connect(&self, address: &str) -> Result<(), BluetoothError> {
        let device = self.device(address)?;
        self.block_on("connect", async {
            if !device.is_paired().await? {
                device.pair().await?;
            }
            device.set_trusted(true).await?;
            device.connect().await
        })
    }

    /// Disconnects the speaker at `address`; it stays paired.
    ///
    /// # Errors
    ///
    /// [`BluetoothError`] when `address` is not one or `BlueZ` cannot disconnect it.
    pub fn disconnect(&self, address: &str) -> Result<(), BluetoothError> {
        let device = self.device(address)?;
        self.block_on("disconnect", device.disconnect())
    }

    /// Forgets the speaker at `address`: it is no longer paired and must be paired again.
    ///
    /// # Errors
    ///
    /// [`BluetoothError`] when `address` is not one or `BlueZ` cannot remove it.
    pub fn forget(&self, address: &str) -> Result<(), BluetoothError> {
        let address = parse(address)?;
        self.block_on("forget", self.adapter.remove_device(address))
    }

    /// The device at `address`.
    fn device(&self, address: &str) -> Result<Device, BluetoothError> {
        let device = self.adapter.device(parse(address)?);
        device.map_err(|error| BluetoothError::new("device", error))
    }
}

/// `address` as `AA:BB:CC:DD:EE:FF`.
pub(crate) fn parse(address: &str) -> Result<Address, BluetoothError> {
    address
        .parse()
        .map_err(|error| BluetoothError::new("address", error))
}

#[cfg(test)]
mod tests;
