//! Controller enumeration functionality

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Sony's USB Vendor ID
pub const SONY_VENDOR_ID: u16 = 0x054C;

/// Product IDs for supported controllers
pub mod product_ids {
    /// DualShock 4 v1
    pub const DS4_V1: u16 = 0x05C4;
    /// DualShock 4 v2
    pub const DS4_V2: u16 = 0x09CC;
    /// DualSense
    pub const DUALSENSE: u16 = 0x0CE6;
    /// DualSense Edge
    pub const DUALSENSE_EDGE: u16 = 0x0DF2;
}

/// Errors that can occur during enumeration
#[derive(Error, Debug)]
pub enum EnumerateError {
    #[error("Failed to initialize HID API: {0}")]
    HidApiInit(String),
    #[error("Failed to enumerate devices: {0}")]
    EnumerateFailed(String),
}

/// Information about a connected controller
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ControllerInfo {
    /// Unique path to the HID device
    pub path: String,
    /// Human-readable product name
    pub name: String,
    /// Type of controller
    pub controller_type: ControllerType,
    /// Connection method
    pub connection: ConnectionType,
    /// USB Vendor ID
    pub vendor_id: u16,
    /// USB Product ID
    pub product_id: u16,
}

/// Supported controller types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ControllerType {
    /// Sony DualShock 4 (PS4)
    DualShock4,
    /// Sony DualSense (PS5)
    DualSense,
    /// Sony DualSense Edge (PS5 Pro controller)
    DualSenseEdge,
}

/// Connection type for the controller
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConnectionType {
    /// Connected via USB cable
    Usb,
    /// Connected via Bluetooth
    Bluetooth,
}

/// Enumerate all connected PlayStation controllers
pub fn enumerate_controllers() -> Result<Vec<ControllerInfo>, EnumerateError> {
    // TODO: Implement in GREEN phase
    unimplemented!("enumerate_controllers not yet implemented")
}

/// Determine controller type from product ID
pub fn controller_type_from_product_id(product_id: u16) -> Option<ControllerType> {
    match product_id {
        product_ids::DS4_V1 | product_ids::DS4_V2 => Some(ControllerType::DualShock4),
        product_ids::DUALSENSE => Some(ControllerType::DualSense),
        product_ids::DUALSENSE_EDGE => Some(ControllerType::DualSenseEdge),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_controller_type_from_ds4_v1_product_id() {
        // Given the DS4 v1 product ID
        let product_id = product_ids::DS4_V1;

        // When we determine the controller type
        let result = controller_type_from_product_id(product_id);

        // Then it should be DualShock4
        assert_eq!(result, Some(ControllerType::DualShock4));
    }

    #[test]
    fn test_controller_type_from_ds4_v2_product_id() {
        // Given the DS4 v2 product ID
        let product_id = product_ids::DS4_V2;

        // When we determine the controller type
        let result = controller_type_from_product_id(product_id);

        // Then it should be DualShock4
        assert_eq!(result, Some(ControllerType::DualShock4));
    }

    #[test]
    fn test_controller_type_from_dualsense_product_id() {
        // Given the DualSense product ID
        let product_id = product_ids::DUALSENSE;

        // When we determine the controller type
        let result = controller_type_from_product_id(product_id);

        // Then it should be DualSense
        assert_eq!(result, Some(ControllerType::DualSense));
    }

    #[test]
    fn test_controller_type_from_dualsense_edge_product_id() {
        // Given the DualSense Edge product ID
        let product_id = product_ids::DUALSENSE_EDGE;

        // When we determine the controller type
        let result = controller_type_from_product_id(product_id);

        // Then it should be DualSenseEdge
        assert_eq!(result, Some(ControllerType::DualSenseEdge));
    }

    #[test]
    fn test_controller_type_from_unknown_product_id() {
        // Given an unknown product ID
        let product_id = 0xFFFF;

        // When we determine the controller type
        let result = controller_type_from_product_id(product_id);

        // Then it should be None
        assert_eq!(result, None);
    }

    #[test]
    fn test_sony_vendor_id_is_correct() {
        // Sony's vendor ID should be 0x054C
        assert_eq!(SONY_VENDOR_ID, 0x054C);
    }
}
