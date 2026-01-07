# Noridoc: HID Module

Path: @/crates/core/src/hid

### Overview

The HID module handles PlayStation controller enumeration, device identification, and automatic connect/disconnect detection. It provides the entry point for discovering devices via hidapi and a polling-based watcher for real-time controller events.

### How it fits into the larger codebase

This module is the entry point for controller discovery:

- `enumerate_controllers()` scans for Sony HID devices and returns `ControllerInfo` structures
- `ControllerWatcher` polls for changes and emits `ControllerEvent`s via tokio channels
- `@/tauri-app/src-tauri/src/lib.rs` spawns the watcher on startup and translates events to Tauri frontend events
- The `ControllerType` determines which protocol parser (`@/crates/core/src/protocol`) to use

```
+------------------------+
|  ControllerWatcher     |
|  (poll-based async)    |
+-----------+------------+
            | ControllerEvent::Connected/Disconnected
            v
+-----------+------------+
|  Tauri Backend         |  --> emit("controller-change")
|  start_controller_     |
|  watcher()             |
+-----------+------------+
            |
            v
+-----------+------------+
|  Frontend JS           |
|  listen("controller-   |
|  change")              |
+------------------------+
```

### Core Implementation

**enumerate.rs:**

| Constant | Value | Purpose |
|----------|-------|---------|
| `SONY_VENDOR_ID` | 0x054C | Sony's USB Vendor ID for filtering |
| `product_ids::DS4_V1` | 0x05C4 | DualShock 4 v1 |
| `product_ids::DS4_V2` | 0x09CC | DualShock 4 v2 |
| `product_ids::DUALSENSE` | 0x0CE6 | DualSense |
| `product_ids::DUALSENSE_EDGE` | 0x0DF2 | DualSense Edge |

`enumerate_controllers()` uses hidapi to:
1. Filter devices by `SONY_VENDOR_ID` (0x054C)
2. Match product ID to known controller types
3. Detect USB vs Bluetooth via interface number (USB = interface 3, Bluetooth = interface -1)
4. Skip duplicate interfaces to avoid reporting the same controller multiple times

`compare_controller_lists(previous, current)` compares controller lists by `path` field and returns `(added, removed)` tuples.

**watcher.rs:**

| Type | Purpose |
|------|---------|
| `ControllerWatcher` | Async polling loop that detects changes |
| `WatcherConfig` | Configuration: `poll_interval_ms` (default 1000), `emit_initial_state` |
| `ControllerEvent` | Enum: `Connected(ControllerInfo)`, `Disconnected(ControllerInfo)`, `Error(String)` |

The watcher maintains an internal list of previously-seen controllers, calls `enumerate_controllers()` on each poll, and emits events for differences. It uses `tokio::sync::mpsc` for event delivery.

### Things to Know

- **Polling-based detection**: Native hotplug events are not used; detection happens via periodic polling (default 1000ms interval). This is simpler but slightly delayed compared to OS-level hotplug.
- **Interface filtering**: USB controllers appear on multiple HID interfaces. Only interface 3 (USB) or -1 (Bluetooth) are used to avoid duplicates.
- **Path as identity**: The HID device `path` is used as the unique identifier for matching controllers across enumerations.
- Both DS4 v1 (0x05C4) and DS4 v2 (0x09CC) map to `ControllerType::DualShock4`.
- The connection type (USB vs Bluetooth) affects HID report format in `@/crates/core/src/protocol`.

Created and maintained by Nori.
