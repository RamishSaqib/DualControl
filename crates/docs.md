# Noridoc: Crates

Path: @/crates

### Overview

The crates directory contains the core Rust libraries that power DualControl. These crates are workspace members defined in `@/Cargo.toml` and share common dependencies and versioning.

### How it fits into the larger codebase

This directory houses two library crates that form the foundation of DualControl:

| Crate | Description |
|-------|-------------|
| `core` | All controller logic: HID enumeration, protocol parsing, profiles, output features |
| `vigem` | ViGEmBus integration for Xbox 360 controller emulation |

The relationship between crates is unidirectional: `vigem` depends on `core` for the `ControllerState` type, enabling conversion from PlayStation input to Xbox format.

### Core Implementation

Both crates use workspace-level package metadata:
- Version: 0.1.0
- Edition: Rust 2021
- License: MIT

The `core` crate is the foundation; it has no internal dependencies on other DualControl crates. The `vigem` crate wraps the external `vigem-client` crate and depends on `core` for input types.

### Things to Know

- Both crates compile independently and can be used without the Tauri application.
- The `vigem` crate will fail to connect if ViGEmBus driver is not installed on the system.

Created and maintained by Nori.
