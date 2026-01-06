# Noridoc: HID Module

Path: @/crates/core/src/hid

### Overview

The HID module handles PlayStation controller enumeration and device identification. It provides types for representing connected controllers and functions for discovering devices by USB vendor/product IDs.

### How it fits into the larger codebase

This module is the entry point for controller discovery. The `enumerate_controllers()` function returns `ControllerInfo` structures that are:

- Used by `@/tauri-app/src-tauri/src/lib.rs` to populate the controller list in the UI
- Used to determine which protocol parser to invoke (DS4 vs DualSense)
- Stored in `ControllerSession` (`@/crates/core/src/service`) for session tracking

### Core Implementation

The module consists of a single file `enumerate.rs` with the following key components:

**Constants:**
| Constant | Value | Purpose |
|----------|-------|---------|
| `SONY_VENDOR_ID` | 0x054C | Sony's USB Vendor ID for filtering HID devices |
| `product_ids::DS4_V1` | 0x05C4 | DualShock 4 v1 |
| `product_ids::DS4_V2` | 0x09CC | DualShock 4 v2 |
| `product_ids::DUALSENSE` | 0x0CE6 | DualSense |
| `product_ids::DUALSENSE_EDGE` | 0x0DF2 | DualSense Edge |

**Types:**
- `ControllerType`: Enum distinguishing DualShock4, DualSense, DualSenseEdge
- `ConnectionType`: Enum for USB vs Bluetooth connection
- `ControllerInfo`: Struct with device path, name, type, connection, and IDs

**Functions:**
- `controller_type_from_product_id(u16) -> Option<ControllerType>`: Maps product ID to controller type
- `enumerate_controllers() -> Result<Vec<ControllerInfo>, EnumerateError>`: Discovers connected controllers

### Things to Know

- `enumerate_controllers()` is currently unimplemented and panics with `unimplemented!()`. This is intentional TDD scaffolding awaiting the GREEN implementation phase.
- Both DS4 v1 (0x05C4) and DS4 v2 (0x09CC) map to `ControllerType::DualShock4`.
- The connection type (USB vs Bluetooth) affects HID report format in `@/crates/core/src/protocol` - USB reports are 64 bytes, Bluetooth reports are larger.

Created and maintained by Nori.
