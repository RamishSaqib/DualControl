# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Build Commands

```bash
# Build all workspace crates
cargo build --workspace

# Build in release mode
cargo build --workspace --release

# Run all tests
cargo test --workspace

# Run tests for a single crate
cargo test -p dualcontrol-core
cargo test -p dualcontrol-vigem

# Run a specific test
cargo test -p dualcontrol-core test_parse_ds4_neutral_sticks

# Check for warnings/errors without building
cargo check --workspace

# Format code
cargo fmt --all

# Run linter
cargo clippy --workspace
```

### Tauri App

```bash
cd tauri-app

# Install frontend dependencies
npm install

# Development mode (runs Vite + Tauri)
npm run tauri dev

# Build production app
npm run tauri build
```

## Architecture

DualControl is a Windows-only PlayStation controller manager with Xbox 360 emulation via ViGEmBus.

```
┌─────────────────────────────────────────────────────────────┐
│                    tauri-app (Desktop UI)                   │
│  Frontend: Vite + vanilla JS/HTML                           │
│  Backend: Tauri IPC commands in src-tauri/src/lib.rs        │
└───────────────────────┬─────────────────────────────────────┘
                        │ depends on
        ┌───────────────┴───────────────┐
        │                               │
        v                               v
┌───────────────────┐         ┌─────────────────────┐
│  dualcontrol-core │         │  dualcontrol-vigem  │
│  (crates/core)    │<────────│  (crates/vigem)     │
│                   │ depends │                     │
│  - HID enumeration│         │  - vigem-client     │
│  - Protocol parse │         │  - Xbox360State     │
│  - Profiles       │         │  - Y-axis inversion │
│  - Output/LEDs    │         │                     │
│  - Service layer  │         │                     │
└───────────────────┘         └─────────────────────┘
```

### Data Flow

1. **HID Layer** (`core/hid`): Enumerates PlayStation controllers via `hidapi`
2. **Protocol Layer** (`core/protocol`): Parses 64-byte USB HID reports into `ControllerState`
3. **Profile Layer** (`core/profile`): Applies user settings (deadzones, curves, button mappings)
4. **Service Layer** (`core/service`): `ControllerSession` processes raw input using active profile
5. **ViGEm Layer** (`vigem`): Converts `ControllerState` to `Xbox360State` (inverts Y-axis)
6. **Output Layer** (`core/output`): Sends adaptive triggers, LEDs, haptics back to controller

### Key Types

| Type | Location | Purpose |
|------|----------|---------|
| `ControllerState` | `core/protocol/state.rs` | Unified input state from any PlayStation controller |
| `Profile` | `core/profile/settings.rs` | User configuration (deadzones, curves, mappings) |
| `ProcessedState` | `core/service/mod.rs` | Input after profile transformations |
| `Xbox360State` | `vigem/xbox360.rs` | Xbox 360 gamepad state for ViGEmBus |
| `AppState` | `tauri-app/src-tauri/src/lib.rs` | Mutex-wrapped Tauri application state |

## Important Conventions

### Stick Values
- Raw USB: 0-255 (128 = center)
- Internal: i8 -128 to 127 (0 = center)
- PlayStation Y-axis: up = positive
- Xbox Y-axis: up = negative (inverted in vigem layer)

### HID Report Format
- USB reports are 64 bytes with Report ID 0x01 at byte 0
- DS4 and DualSense have different button/trigger byte offsets
- See `core/protocol/ds4.rs` and `core/protocol/dualsense.rs` for layouts

### D-pad Encoding
4-bit value in lower nibble: 0=Up, 1=Up-Right, 2=Right, ... 7=Up-Left, 8+=Neutral

### Profile System
- Presets: `Profile::default()`, `Profile::fps_preset()`, `Profile::racing_preset()`
- All profile types are JSON serializable with `serde(default)` for partial updates
- Deadzone shapes: Circle (radial), Square (max axis), Cross (per-axis)

## Platform Notes

- Windows-only due to ViGEmBus driver requirement
- ViGEm check happens once at Tauri app startup via `VigemBus::is_available()`
- If ViGEmBus isn't installed, `vigem` crate operations will fail gracefully
