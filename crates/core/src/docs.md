# Noridoc: Core Source

Path: @/crates/core/src

### Overview

The source directory for dualcontrol-core, containing all module implementations for controller handling, protocol parsing, output features, profile management, and service orchestration.

### How it fits into the larger codebase

The `lib.rs` file is the crate entry point and defines the public API by re-exporting types from submodules:

| Submodule | Purpose |
|-----------|---------|
| `hid/` | HID device enumeration, controller type identification |
| `protocol/` | DS4 and DualSense input report parsing |
| `output/` | DualSense output report generation (triggers, LEDs, haptics) |
| `profile/` | User profiles with button mapping, stick/trigger settings |
| `service/` | Controller session management and input processing |

### Core Implementation

The module structure follows Rust conventions with each subdirectory containing a `mod.rs` that re-exports submodule types. The `lib.rs` provides a flat namespace for commonly used types:

```rust
// Example imports enabled by lib.rs re-exports
use dualcontrol_core::{
    enumerate_controllers, ControllerInfo,          // from hid
    ControllerWatcher, ControllerEvent, WatcherConfig, // from hid/watcher
    ControllerState, parse_ds4_usb_report,          // from protocol
    DualSenseOutput, AdaptiveTriggerEffect,         // from output
    Profile, ButtonMapping,                          // from profile
    ControllerSession, ProcessedState,               // from service
};
```

### Things to Know

- All public types derive `Serialize` and `Deserialize` via serde for JSON serialization in profiles and IPC.
- Error types use `thiserror` for structured error handling with `#[error(...)]` attribute macros.
- Test modules are embedded in each source file using `#[cfg(test)]`.
- The `hid` module now exports watcher types (`ControllerWatcher`, `ControllerEvent`, `WatcherConfig`) for automatic controller detection.

Created and maintained by Nori.
