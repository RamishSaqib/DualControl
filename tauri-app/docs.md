# Noridoc: Tauri Application

Path: @/tauri-app

### Overview

The Tauri desktop application providing a modern web-based UI for DualControl. It combines a Rust backend for controller operations with an HTML/CSS/JS frontend for user interaction.

### How it fits into the larger codebase

The Tauri app is the user-facing component that ties together the core library functionality:

```
+------------------------+
|     Web Frontend       |
|  (HTML/CSS/JS)         |
|  index.html, src/      |
+-----------+------------+
            |
            | invoke('command', args)
            v
+-----------+------------+
|    Tauri IPC Layer     |
|    src-tauri/src/      |
+-----------+------------+
            |
            | dualcontrol_core::*
            | dualcontrol_vigem::*
            v
+-----------+------------+
|   Core Library Crates  |
+------------------------+
```

### Core Implementation

**Directory Structure:**
| Path | Purpose |
|------|---------|
| `index.html` | Main HTML page with complete UI structure |
| `src/main.js` | Frontend JavaScript, IPC calls, UI logic |
| `src/styles.css` | Dark theme CSS styling |
| `src-tauri/` | Rust backend for Tauri |
| `package.json` | npm configuration |
| `vite.config.js` | Vite bundler configuration |

**Frontend Features:**
- Controller list with scan functionality
- Profile selection and management (save, new, delete)
- Tabbed interface: Buttons, Sticks, Triggers, LEDs, Haptics
- Real-time setting adjustments via sliders and dropdowns
- Color picker for lightbar with preset colors

**Backend IPC Commands:**
| Command | Purpose |
|---------|---------|
| `get_status` | System status (ViGEm, controller count, active profile) |
| `scan_controllers` | Enumerate connected PlayStation controllers |
| `get_profiles` | List available profiles |
| `get_active_profile` | Get current profile details |
| `set_active_profile` | Switch to named profile |
| `save_profile` | Save/update profile |
| `delete_profile` | Remove profile by name |
| `set_lightbar` | Set controller lightbar RGB color |
| `set_trigger_effect` | Configure adaptive trigger |
| `test_rumble` | Test haptic motors |

### Things to Know

- **Tauri v2**: Uses Tauri 2.x with `tauri-plugin-shell` and `@tauri-apps/api` v2.
- **Event-driven controller detection**: The backend runs a `ControllerWatcher` that polls for controller changes and emits `controller-change` events to the frontend. Users do not need to manually scan.
- **ViGEm status monitoring**: A background task polls `VigemBus::is_available()` every 5 seconds and emits `vigem-status` events on changes.
- **State management**: `AppState` uses `Mutex` wrappers for thread-safe access to profiles, controllers, and settings.
- **Fallback for non-Tauri**: The frontend checks `window.__TAURI__` and falls back to dev mode without backend.

Created and maintained by Nori.
