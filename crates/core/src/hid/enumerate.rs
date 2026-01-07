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
    let api = hidapi::HidApi::new().map_err(|e| EnumerateError::HidApiInit(e.to_string()))?;

    let mut controllers = Vec::new();

    for device in api.device_list() {
        // Only check Sony devices
        if device.vendor_id() != SONY_VENDOR_ID {
            continue;
        }

        // Check if it's a supported controller
        let controller_type = match controller_type_from_product_id(device.product_id()) {
            Some(ct) => ct,
            None => continue,
        };

        // Determine connection type based on interface number
        // USB: interface 3, Bluetooth: interface -1 or other
        let connection = if device.interface_number() == 3 || device.interface_number() == -1 {
            // For DualSense, USB uses interface 3
            // Bluetooth typically shows as -1
            if device.interface_number() == -1 {
                ConnectionType::Bluetooth
            } else {
                ConnectionType::Usb
            }
        } else {
            // Skip other interfaces to avoid duplicates
            continue;
        };

        let name = device
            .product_string()
            .map(|s| s.to_string())
            .unwrap_or_else(|| format!("{:?}", controller_type));

        let path = device.path().to_string_lossy().to_string();

        controllers.push(ControllerInfo {
            path,
            name,
            controller_type,
            connection,
            vendor_id: device.vendor_id(),
            product_id: device.product_id(),
        });
    }

    Ok(controllers)
}

/// Compare two controller lists and return the differences
///
/// Returns a tuple of (added_controllers, removed_controllers)
/// Controllers are matched by their path (unique device identifier)
pub fn compare_controller_lists(
    previous: &[ControllerInfo],
    current: &[ControllerInfo],
) -> (Vec<ControllerInfo>, Vec<ControllerInfo>) {
    // Find controllers that are in current but not in previous (added)
    let added: Vec<ControllerInfo> = current
        .iter()
        .filter(|c| !previous.iter().any(|p| p.path == c.path))
        .cloned()
        .collect();

    // Find controllers that are in previous but not in current (removed)
    let removed: Vec<ControllerInfo> = previous
        .iter()
        .filter(|p| !current.iter().any(|c| c.path == p.path))
        .cloned()
        .collect();

    (added, removed)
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

    // Helper to create test ControllerInfo
    fn make_test_controller(path: &str, controller_type: ControllerType) -> ControllerInfo {
        ControllerInfo {
            path: path.to_string(),
            name: format!("{:?}", controller_type),
            controller_type,
            connection: ConnectionType::Usb,
            vendor_id: SONY_VENDOR_ID,
            product_id: product_ids::DUALSENSE,
        }
    }

    #[test]
    fn test_compare_controller_lists_detects_added_controller() {
        // Given an empty previous list and a list with one controller
        let previous: Vec<ControllerInfo> = vec![];
        let current = vec![make_test_controller("/dev/hid0", ControllerType::DualSense)];

        // When we compare the lists
        let (added, removed) = compare_controller_lists(&previous, &current);

        // Then the new controller should be in the added list
        assert_eq!(added.len(), 1);
        assert_eq!(added[0].path, "/dev/hid0");
        assert_eq!(removed.len(), 0);
    }

    #[test]
    fn test_compare_controller_lists_detects_removed_controller() {
        // Given a previous list with one controller and an empty current list
        let previous = vec![make_test_controller("/dev/hid0", ControllerType::DualSense)];
        let current: Vec<ControllerInfo> = vec![];

        // When we compare the lists
        let (added, removed) = compare_controller_lists(&previous, &current);

        // Then the old controller should be in the removed list
        assert_eq!(added.len(), 0);
        assert_eq!(removed.len(), 1);
        assert_eq!(removed[0].path, "/dev/hid0");
    }

    #[test]
    fn test_compare_controller_lists_detects_both_added_and_removed() {
        // Given different controllers in previous and current lists
        let previous = vec![make_test_controller(
            "/dev/hid0",
            ControllerType::DualShock4,
        )];
        let current = vec![make_test_controller("/dev/hid1", ControllerType::DualSense)];

        // When we compare the lists
        let (added, removed) = compare_controller_lists(&previous, &current);

        // Then we should detect both the addition and removal
        assert_eq!(added.len(), 1);
        assert_eq!(added[0].path, "/dev/hid1");
        assert_eq!(removed.len(), 1);
        assert_eq!(removed[0].path, "/dev/hid0");
    }

    #[test]
    fn test_compare_controller_lists_no_changes() {
        // Given identical lists
        let previous = vec![make_test_controller("/dev/hid0", ControllerType::DualSense)];
        let current = vec![make_test_controller("/dev/hid0", ControllerType::DualSense)];

        // When we compare the lists
        let (added, removed) = compare_controller_lists(&previous, &current);

        // Then no changes should be detected
        assert_eq!(added.len(), 0);
        assert_eq!(removed.len(), 0);
    }
}
