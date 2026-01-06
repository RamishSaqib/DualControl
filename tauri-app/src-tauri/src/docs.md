# Noridoc: Tauri Backend Source

Path: @/tauri-app/src-tauri/src

### Overview

Source directory for the Tauri backend containing the application entry point and IPC command implementations.

### How it fits into the larger codebase

| File | Purpose |
|------|---------|
| `main.rs` | Entry point, calls `run()` from lib |
| `lib.rs` | All application logic, state, IPC commands |

The split between `main.rs` and `lib.rs` follows Tauri convention for supporting both desktop and mobile targets (via `#[cfg_attr(mobile, tauri::mobile_entry_point)]`).

### Core Implementation

**main.rs:**
- Hides Windows console in release builds
- Delegates to `dualcontrol_app::run()`

**lib.rs:**
- Defines `AppState` with `Mutex`-wrapped fields
- Implements `Default` for `AppState` (creates preset profiles, checks ViGEm)
- Defines `ControllerInfoDto`, `ProfileDto`, `SystemStatus` DTOs
- Implements all `#[tauri::command]` handlers
- `run()` function builds and starts Tauri app with state and commands registered

### Things to Know

- All IPC commands acquire locks on `AppState` fields synchronously via `.lock().unwrap()`.
- The `run()` function uses `tauri::generate_handler![]` macro to register command names.

Created and maintained by Nori.
