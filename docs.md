# Noridoc: DualControl

Path: @/

### Overview

DualControl is a Rust workspace application for PlayStation controller management on Windows. It enables users to connect DualShock 4, DualSense, and DualSense Edge controllers, customize their behavior through profiles, and emulate Xbox 360 controllers via ViGEmBus for broad game compatibility.

### How it fits into the larger codebase

This is the root of the repository. The workspace contains three main components:

```
                    +-------------------+
                    |   tauri-app       |
                    |  (Desktop UI)     |
                    +--------+----------+
                             |
          +------------------+------------------+
          |                                     |
+---------v----------+              +-----------v---------+
|  dualcontrol-core  |              |  dualcontrol-vigem  |
|   (Core Library)   |<-------------+  (Xbox Emulation)   |
+--------------------+              +---------------------+
```

| Crate | Path | Purpose |
|-------|------|---------|
| dualcontrol-core | `@/crates/core` | HID communication, protocol parsing, profiles, input processing |
| dualcontrol-vigem | `@/crates/vigem` | ViGEmBus wrapper for Xbox 360 controller emulation |
| dualcontrol-app | `@/tauri-app/src-tauri` | Tauri desktop application with IPC commands |

### Core Implementation

The workspace uses Rust 2021 edition with shared dependencies managed at the workspace level (`@/Cargo.toml`). Key shared dependencies include:

- **tokio**: Async runtime for controller polling and event loops
- **serde/serde_json**: Serialization for profiles and IPC
- **hidapi**: Low-level HID device communication
- **thiserror/anyhow**: Error handling

The data flow for controller input follows this path:

1. **HID Layer** (`core/hid`): Enumerates and opens PlayStation controllers
2. **Protocol Layer** (`core/protocol`): Parses raw HID reports into `ControllerState`
3. **Profile Layer** (`core/profile`): Applies user settings (deadzones, curves, mappings)
4. **Service Layer** (`core/service`): Coordinates input polling and output updates
5. **ViGEm Layer** (`vigem`): Converts to Xbox format and sends to virtual controller
6. **Output Layer** (`core/output`): Sends adaptive triggers, LEDs, haptics back to controller

### Things to Know

- **Windows-only**: The ViGEmBus driver is Windows-specific. The HID layer uses `hidapi` which is cross-platform, but full functionality requires Windows.
- **USB vs Bluetooth**: Both connection types are supported but have different HID report formats. USB reports are 64 bytes; Bluetooth reports are larger with different offsets.
- **Stick Y-axis inversion**: PlayStation uses Y-up positive, Xbox uses Y-down positive. The vigem layer inverts Y coordinates during conversion.
- **Report IDs**: Both DS4 and DualSense use report ID 0x01 for USB input, and report ID 0x02 for USB output.

Created and maintained by Nori.
