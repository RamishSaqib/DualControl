# Noridoc: dualcontrol-core

Path: @/crates/core

### Overview

The core library crate providing all controller functionality for DualControl. This crate handles HID device enumeration, protocol parsing for DS4 and DualSense controllers, profile management, controller output features (LEDs, haptics, adaptive triggers), and input processing services.

### How it fits into the larger codebase

This crate is the foundation of DualControl. Both `@/crates/vigem` and `@/tauri-app/src-tauri` depend on it for:

- **ControllerState**: The unified input representation consumed by ViGEm for Xbox conversion
- **Profile**: The configuration structure used by the Tauri UI for profile management
- **Output types**: `AdaptiveTriggerEffect`, `LightbarColor`, `PlayerLeds` used by Tauri IPC commands
- **HID types**: `ControllerInfo`, `ControllerType` used for UI display

The library is organized into submodules, each with a specific responsibility:

```
lib.rs (re-exports)
    |
    +-- hid/        Controller enumeration
    +-- protocol/   Input report parsing
    +-- output/     Output report generation
    +-- profile/    User configuration
    +-- service/    Session management
```

### Core Implementation

The `lib.rs` file serves as the public API surface, re-exporting types from submodules. Key exports include:

| Module | Key Types |
|--------|-----------|
| hid | `ControllerInfo`, `ControllerType`, `ConnectionType`, `enumerate_controllers()` |
| protocol | `ControllerState`, `parse_ds4_usb_report()`, `parse_dualsense_usb_report()` |
| output | `AdaptiveTriggerEffect`, `DualSenseOutput`, `LightbarColor`, `PlayerLeds` |
| profile | `Profile`, `ButtonMapping`, `StickSettings`, `TriggerSettings` |
| service | `ControllerSession`, `ProcessedState`, `ServiceConfig` |

The typical flow for processing controller input:

1. Call `enumerate_controllers()` to discover connected devices
2. Open the HID device and read 64-byte USB reports
3. Parse with `parse_ds4_usb_report()` or `parse_dualsense_usb_report()` into `ControllerState`
4. Create a `ControllerSession` with a `Profile`
5. Call `session.process(raw_state)` to apply deadzone/curve/mapping transformations
6. Use `ProcessedState.to_controller_state()` for output

### Things to Know

- The crate uses `hidapi` for HID communication, which requires native USB access.
- All protocol parsing functions validate report length and report ID before processing.
- Stick values use signed i8 range (-128 to 127) with 0 as center, not the raw USB 0-255 range.
- The `enumerate_controllers()` function is currently unimplemented (returns a placeholder error) - this is marked as TODO for GREEN phase.

Created and maintained by Nori.
