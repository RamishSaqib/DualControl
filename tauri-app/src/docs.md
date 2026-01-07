# Noridoc: Frontend Source

Path: @/tauri-app/src

### Overview

Frontend source directory containing the JavaScript application logic and CSS styling for the DualControl web UI. The frontend subscribes to backend events for real-time controller detection.

### How it fits into the larger codebase

| File | Purpose |
|------|---------|
| `main.js` | Application logic, Tauri IPC calls, backend event listeners |
| `styles.css` | Dark theme CSS with custom properties |

These files are loaded by `@/tauri-app/index.html` and communicate with `@/tauri-app/src-tauri/src/lib.rs` via:
- `invoke()`: Request/response IPC commands
- `listen()`: Subscribe to backend-emitted events

```
                         invoke('scan_controllers')
+------------------+  -------------------------------->  +------------------+
|   Frontend JS    |                                    |  Tauri Backend   |
|   main.js        |  <-------------------------------- |  lib.rs          |
+------------------+         emit('controller-change')  +------------------+
```

### Core Implementation

**main.js:**

Global state:
- `currentProfile`: Active profile object
- `controllers`: Array of discovered controllers

Initialization flow:
1. `setupEventListeners()`: Bind UI events
2. `setupBackendEventListeners()`: Subscribe to backend events
3. `refreshStatus()`: Get ViGEm status, controller count
4. `loadProfiles()`: Populate profile dropdown
5. Controller list populated automatically by `controller-change` events (no initial `scanControllers()` call needed)

Backend event subscriptions:
| Event | Handler |
|-------|---------|
| `controller-change` | Add/remove controller from `controllers` array, update UI |
| `vigem-status` | Update ViGEm status indicator |

Key functions:
| Function | Purpose |
|----------|---------|
| `setupBackendEventListeners()` | Registers `listen()` callbacks for backend events |
| `scanControllers()` | Manual rescan via `scan_controllers` IPC (button changed to "Rescan") |
| `updateControllerList()` | Renders `controllers` array to DOM |
| `updateVigemStatus(available)` | Updates ViGEm status indicator text and styling |

Development fallback:
- Checks `window.__TAURI__` at startup
- If missing, sets up basic UI without backend calls

**styles.css:**

CSS custom properties for theming:
```css
--bg-primary: #1a1a2e
--bg-secondary: #16213e
--bg-tertiary: #0f3460
--accent: #e94560
--text-primary: #eee
--text-secondary: #aaa
--success: #4ade80
--error: #f87171
```

Key UI components:
- `.header`: App title, status indicators
- `.sidebar`: Controller list, profile selector
- `.tabs`, `.tab`: Tab navigation
- `.panel`: Tab content containers

### Things to Know

- **Event-driven updates**: Controllers auto-appear/disappear without user action. The backend watcher emits `controller-change` events, and the frontend updates the list reactively.
- **No framework**: Pure vanilla JavaScript, no React/Vue/etc.
- **Tauri API v2**: Uses `window.__TAURI__.core.invoke()` and `window.__TAURI__.event.listen()`.
- **Rescan button**: The scan button is labeled "Rescan" since initial detection is automatic; it provides a manual fallback.

Created and maintained by Nori.
