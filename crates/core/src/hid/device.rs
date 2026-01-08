//! HID device access - opening and reading from controllers
//!
//! This module provides functionality to open HID devices and read input reports.

use super::{ConnectionType, ControllerInfo, ControllerType};
use crate::protocol::{
    ds4::parse_ds4_usb_report,
    dualsense::{parse_dualsense_bt_report, parse_dualsense_usb_report},
    ControllerState,
};
use thiserror::Error;

/// Errors that can occur with HID device operations
#[derive(Error, Debug)]
pub enum HidDeviceError {
    #[error("Failed to initialize HID API: {0}")]
    ApiInit(String),
    #[error("Failed to open device: {0}")]
    OpenFailed(String),
    #[error("Failed to read from device: {0}")]
    ReadFailed(String),
    #[error("Read timeout")]
    Timeout,
    #[error("Failed to parse report: {0}")]
    ParseFailed(String),
    #[error("Failed to write to device: {0}")]
    WriteFailed(String),
}

/// An open HID device for reading input
pub struct HidDevice {
    device: hidapi::HidDevice,
    controller_type: ControllerType,
    connection_type: ConnectionType,
    buffer: [u8; 78], // Large enough for BT reports
}

impl HidDevice {
    /// Open a HID device by its path
    pub fn open(info: &ControllerInfo) -> Result<Self, HidDeviceError> {
        let api = hidapi::HidApi::new().map_err(|e| HidDeviceError::ApiInit(e.to_string()))?;

        let device = api
            .open_path(
                std::ffi::CString::new(info.path.clone())
                    .unwrap()
                    .as_c_str(),
            )
            .map_err(|e| HidDeviceError::OpenFailed(e.to_string()))?;

        // Set non-blocking mode for responsive reading
        device
            .set_blocking_mode(false)
            .map_err(|e| HidDeviceError::OpenFailed(e.to_string()))?;

        Ok(Self {
            device,
            controller_type: info.controller_type,
            connection_type: info.connection,
            buffer: [0u8; 78],
        })
    }

    /// Read raw input report from the device
    ///
    /// Returns the number of bytes read, or 0 if no data available (non-blocking)
    pub fn read_raw(&mut self) -> Result<usize, HidDeviceError> {
        match self.device.read(&mut self.buffer) {
            Ok(n) => Ok(n),
            Err(e) => Err(HidDeviceError::ReadFailed(e.to_string())),
        }
    }

    /// Read input report with timeout
    ///
    /// Returns the number of bytes read, or error if timeout
    pub fn read_raw_timeout(&mut self, timeout_ms: i32) -> Result<usize, HidDeviceError> {
        match self.device.read_timeout(&mut self.buffer, timeout_ms) {
            Ok(0) => Err(HidDeviceError::Timeout),
            Ok(n) => Ok(n),
            Err(e) => Err(HidDeviceError::ReadFailed(e.to_string())),
        }
    }

    /// Read and parse input into a ControllerState
    ///
    /// Non-blocking - returns None if no data available
    pub fn read_state(&mut self) -> Result<Option<ControllerState>, HidDeviceError> {
        let bytes_read = self.read_raw()?;
        if bytes_read == 0 {
            return Ok(None);
        }
        self.parse_buffer(bytes_read).map(Some)
    }

    /// Read and parse input with timeout
    pub fn read_state_timeout(
        &mut self,
        timeout_ms: i32,
    ) -> Result<ControllerState, HidDeviceError> {
        let bytes_read = self.read_raw_timeout(timeout_ms)?;
        self.parse_buffer(bytes_read)
    }

    /// Parse the internal buffer into a ControllerState
    fn parse_buffer(&self, bytes_read: usize) -> Result<ControllerState, HidDeviceError> {
        let report = &self.buffer[..bytes_read];

        match self.controller_type {
            ControllerType::DualShock4 => {
                parse_ds4_usb_report(report).map_err(|e| HidDeviceError::ParseFailed(e.to_string()))
            }
            ControllerType::DualSense | ControllerType::DualSenseEdge => {
                // Use different parser based on connection type
                match self.connection_type {
                    ConnectionType::Bluetooth => parse_dualsense_bt_report(report)
                        .map_err(|e| HidDeviceError::ParseFailed(e.to_string())),
                    ConnectionType::Usb => parse_dualsense_usb_report(report)
                        .map_err(|e| HidDeviceError::ParseFailed(e.to_string())),
                }
            }
        }
    }

    /// Write an output report to the device
    pub fn write(&self, data: &[u8]) -> Result<usize, HidDeviceError> {
        self.device
            .write(data)
            .map_err(|e| HidDeviceError::WriteFailed(e.to_string()))
    }

    /// Get the controller type
    pub fn controller_type(&self) -> ControllerType {
        self.controller_type
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hid_device_error_display() {
        let err = HidDeviceError::Timeout;
        assert_eq!(format!("{}", err), "Read timeout");
    }

    #[test]
    fn test_hid_device_error_parse_failed() {
        let err = HidDeviceError::ParseFailed("invalid report".to_string());
        assert!(format!("{}", err).contains("invalid report"));
    }
}
