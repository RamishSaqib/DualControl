//! HID device enumeration and communication
//!
//! This module handles discovering and communicating with
//! PlayStation controllers over USB and Bluetooth.

pub mod device;
mod enumerate;
pub mod watcher;

pub use device::{HidDevice, HidDeviceError};
pub use enumerate::{
    compare_controller_lists, controller_type_from_product_id, enumerate_controllers, product_ids,
    ConnectionType, ControllerInfo, ControllerType, EnumerateError, SONY_VENDOR_ID,
};
pub use watcher::{ControllerEvent, ControllerWatcher, WatcherConfig};
