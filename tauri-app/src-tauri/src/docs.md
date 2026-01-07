# Noridoc: Tauri Backend Source

Path: @/tauri-app/src-tauri/src

### Overview

Source directory for the Tauri backend containing the application entry point, IPC command implementations, and background tasks for automatic controller detection and ViGEm status monitoring.

### How it fits into the larger codebase

| File | Purpose |
|------|---------|
| `main.rs` | Entry point, calls `run()` from lib (uses `dualcontrol_app_lib` crate name) |
| `lib.rs` | Application logic, state, IPC commands, background tasks |

The split between `main.rs` and `lib.rs` follows Tauri convention for supporting both desktop and mobile targets (via `#[cfg_attr(mobile, tauri::mobile_entry_point)]`).

```
+------------------+     tauri::async_runtime::spawn
|   run() setup    | --------------------------------+
+--------+---------+                                 |
         |                                           |
         | .setup(|app| {...})                       |
         |                                           v
         |                              +------------+------------+
         |                              |  start_controller_      |
         |                              |  watcher()              |
         |                              +------------+------------+
         |                                           |
         |                              +------------+------------+
         |                              |  start_vigem_checker()  |
         |                              +-------------------------+
         v
+--------+---------+
|  IPC Commands    |  <-- Frontend invoke()
+------------------+
```

### Core Implementation

**main.rs:**
- Hides Windows console in release builds
- Delegates to `dualcontrol_app_lib::run()`

**lib.rs:**

State and DTOs:
- `AppState`: Mutex-wrapped fields for `active_profile`, `profiles`, `controllers`, `vigem_available`
- `ControllerInfoDto`, `ProfileDto`, `SystemStatus`: Frontend-facing data structures
- `ControllerEventPayload`, `VigemStatusPayload`: Event payloads for Tauri emit

Background Tasks (spawned in `run()` setup):
| Function | Purpose |
|----------|---------|
| `start_controller_watcher()` | Spawns `ControllerWatcher` from `@/crates/core/src/hid/watcher.rs`, listens for events, updates `AppState`, emits `controller-change` events to frontend |
| `start_vigem_checker()` | Polls `VigemBus::is_available()` every 5 seconds, emits `vigem-status` on changes |

IPC Commands:
| Command | Purpose |
|---------|---------|
| `scan_controllers` | Manual rescan via `enumerate_controllers()` |
| `get_status`, `get_profiles`, etc. | Standard CRUD operations on state |

### Things to Know

- **Event-driven architecture**: The backend emits Tauri events (`controller-change`, `vigem-status`) that the frontend subscribes to via `listen()`. This replaces the need for manual polling from the frontend.
- **Two async tasks**: Controller watching and ViGEm checking run as separate tokio tasks spawned during app setup.
- **State synchronization**: When controller events arrive, the handler both updates `AppState.controllers` and emits the event to the frontend.
- The lib crate is named `dualcontrol_app_lib` (not `dualcontrol_app`) to avoid a .pdb filename collision with the binary on Windows.

Created and maintained by Nori.
