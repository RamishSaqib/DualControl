# Noridoc: Tauri Backend

Path: @/tauri-app/src-tauri

### Overview

The Rust backend for the DualControl Tauri application. This crate implements IPC command handlers that bridge the web frontend with the core controller libraries.

### How it fits into the larger codebase

This backend crate depends on both core library crates:
- `dualcontrol-core`: For `ControllerInfo`, `Profile`, `enumerate_controllers()`, output types
- `dualcontrol-vigem`: For `VigemBus::is_available()` check

```
Frontend (invoke)
        |
        v
#[tauri::command] handlers
        |
        +-- AppState (Mutex-wrapped shared state)
        |       |
        |       +-- active_profile: Profile
        |       +-- profiles: Vec<Profile>
        |       +-- controllers: Vec<ControllerInfo>
        |       +-- vigem_available: bool
        |
        +-- Core library calls
                |
                +-- enumerate_controllers()
                +-- Profile::fps_preset(), etc.
                +-- LightbarColor, AdaptiveTriggerEffect
```

### Core Implementation

**Files:**
| File | Purpose |
|------|---------|
| `Cargo.toml` | Crate configuration with Tauri dependencies |
| `build.rs` | Tauri build script |
| `src/main.rs` | Entry point, calls `dualcontrol_app::run()` |
| `src/lib.rs` | `AppState`, IPC commands, `run()` function |

**AppState:**
Shared application state with `Mutex` protection:
- `active_profile`: Currently selected `Profile`
- `profiles`: Available profiles (Default, FPS, Racing presets)
- `controllers`: Last scan results
- `vigem_available`: ViGEmBus driver status (checked at startup)

**DTO Types:**
- `ControllerInfoDto`: Simplified controller info for frontend
- `ProfileDto`: Name/description for profile list
- `SystemStatus`: Combined status response

**IPC Commands:**
All commands use `State<AppState>` for shared state access:

| Command | Signature |
|---------|-----------|
| `get_status` | `() -> SystemStatus` |
| `scan_controllers` | `() -> Vec<ControllerInfoDto>` |
| `get_profiles` | `() -> Vec<ProfileDto>` |
| `get_active_profile` | `() -> Profile` |
| `set_active_profile` | `(name: String) -> Result<(), String>` |
| `save_profile` | `(profile: Profile) -> Result<(), String>` |
| `delete_profile` | `(name: String) -> Result<(), String>` |
| `set_lightbar` | `(red, green, blue: u8) -> Result<(), String>` |
| `set_trigger_effect` | `(trigger, effect_type: String, params: Value) -> Result<(), String>` |
| `test_rumble` | `(left, right: u8) -> Result<(), String>` |

### Things to Know

- **Stub implementations**: `set_lightbar`, `set_trigger_effect`, and `test_rumble` currently validate parameters but don't send to hardware. They're placeholder for HID output integration.
- **Profile deletion safety**: `delete_profile` ensures at least one profile exists (adds default if empty).
- **ViGEm check at startup**: `AppState::default()` calls `VigemBus::is_available()` once at init.
- **Windows subsystem**: `main.rs` uses `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` to hide console in release builds.

Created and maintained by Nori.
