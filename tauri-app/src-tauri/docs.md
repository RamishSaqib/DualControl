# Noridoc: Tauri Backend

Path: @/tauri-app/src-tauri

### Overview

The Rust backend for the DualControl Tauri application. This crate implements IPC command handlers, background tasks for controller watching and ViGEm status monitoring, and event emission to the frontend.

### How it fits into the larger codebase

This backend crate depends on both core library crates:
- `dualcontrol-core`: For `ControllerInfo`, `Profile`, `enumerate_controllers()`, `ControllerWatcher`, output types
- `dualcontrol-vigem`: For `VigemBus::is_available()` check

```
Frontend
    |
    +-- invoke() ------------> #[tauri::command] handlers
    |                                   |
    +-- listen() <-- emit() --- Background tasks
                                        |
                                        +-- ControllerWatcher (polls for controller changes)
                                        +-- ViGEm checker (polls every 5s)

AppState (Mutex-wrapped shared state)
    +-- active_profile: Profile
    +-- profiles: Vec<Profile>
    +-- controllers: Vec<ControllerInfo>
    +-- vigem_available: bool
```

### Core Implementation

**Files:**
| File | Purpose |
|------|---------|
| `Cargo.toml` | Crate configuration with Tauri dependencies (lib name: `dualcontrol_app_lib`) |
| `build.rs` | Tauri build script |
| `src/main.rs` | Entry point, calls `dualcontrol_app_lib::run()` |
| `src/lib.rs` | `AppState`, IPC commands, background tasks, `run()` function |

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
- `ControllerEventPayload`: Payload for `controller-change` events
- `VigemStatusPayload`: Payload for `vigem-status` events

**Background Tasks (spawned in `run()` setup):**
| Function | Purpose |
|----------|---------|
| `start_controller_watcher(app_handle)` | Spawns `ControllerWatcher`, listens for events, emits `controller-change` to frontend |
| `start_vigem_checker(app_handle)` | Polls `VigemBus::is_available()` every 5s, emits `vigem-status` on changes |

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

- **Event-driven architecture**: The backend emits Tauri events (`controller-change`, `vigem-status`) that the frontend subscribes to. Controllers auto-detect without manual scanning.
- **Stub implementations**: `set_lightbar`, `set_trigger_effect`, and `test_rumble` currently validate parameters but don't send to hardware.
- **Profile deletion safety**: `delete_profile` ensures at least one profile exists (adds default if empty).
- **Lib crate naming**: The lib is named `dualcontrol_app_lib` (not `dualcontrol_app`) to avoid a Windows .pdb filename collision with the binary.
- **Windows subsystem**: `main.rs` uses `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` to hide console in release builds.

Created and maintained by Nori.
