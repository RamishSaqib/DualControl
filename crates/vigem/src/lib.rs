//! DualControl ViGEmBus Bindings
//!
//! This crate provides a high-level wrapper around ViGEmBus for creating
//! virtual Xbox 360 controllers on Windows.

mod xbox360;

pub use xbox360::{VirtualXbox360, Xbox360Error, Xbox360State};

use thiserror::Error;
use vigem_client::Client;

/// Errors that can occur when working with ViGEmBus
#[derive(Error, Debug)]
pub enum VigemError {
    #[error("Failed to connect to ViGEmBus: {0}")]
    ConnectionFailed(String),
    #[error("ViGEmBus driver not installed")]
    DriverNotInstalled,
    #[error("Failed to create virtual controller: {0}")]
    ControllerCreationFailed(String),
}

/// Connection to the ViGEmBus driver
pub struct VigemBus {
    client: Client,
}

impl VigemBus {
    /// Connect to the ViGEmBus driver
    ///
    /// Returns an error if the driver is not installed or connection fails.
    pub fn connect() -> Result<Self, VigemError> {
        let client = Client::connect().map_err(|e| {
            let msg = format!("{:?}", e);
            if msg.contains("not found") || msg.contains("FileNotFound") {
                VigemError::DriverNotInstalled
            } else {
                VigemError::ConnectionFailed(msg)
            }
        })?;

        tracing::info!("Connected to ViGEmBus driver");
        Ok(Self { client })
    }

    /// Create a new virtual Xbox 360 controller
    ///
    /// Note: This consumes the VigemBus connection. For multiple controllers,
    /// create separate connections.
    pub fn create_xbox360(self) -> Result<VirtualXbox360, Xbox360Error> {
        VirtualXbox360::new(self.client)
    }

    /// Get a reference to the underlying client for advanced usage
    pub fn client(&self) -> &Client {
        &self.client
    }

    /// Check if ViGEmBus is available on this system
    pub fn is_available() -> bool {
        Client::connect().is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_available_returns_bool() {
        // This test just verifies the function runs without panicking
        // The actual result depends on whether ViGEmBus is installed
        let _available = VigemBus::is_available();
    }
}
