# Noridoc: Frontend Source

Path: @/tauri-app/src

### Overview

Frontend source directory containing the JavaScript application logic and CSS styling for the DualControl web UI.

### How it fits into the larger codebase

| File | Purpose |
|------|---------|
| `main.js` | Application logic, Tauri IPC calls, event handlers |
| `styles.css` | Dark theme CSS with custom properties |

These files are loaded by `@/tauri-app/index.html` and communicate with `@/tauri-app/src-tauri/src/lib.rs` via Tauri's `invoke()` API.

### Core Implementation

**main.js:**

Global state:
- `currentProfile`: Active profile object
- `controllers`: Array of discovered controllers

Initialization flow:
1. `setupEventListeners()`: Bind UI events
2. `refreshStatus()`: Get ViGEm status, controller count
3. `loadProfiles()`: Populate profile dropdown
4. `scanControllers()`: Initial controller enumeration

Key functions:
| Function | Purpose |
|----------|---------|
| `switchTab(tabName)` | Tab navigation |
| `refreshStatus()` | Calls `get_status` IPC |
| `scanControllers()` | Calls `scan_controllers` IPC |
| `loadProfiles()` | Calls `get_profiles`, `get_active_profile` |
| `loadProfile(name)` | Calls `set_active_profile`, refreshes UI |
| `saveProfile()` | Calls `save_profile` with `currentProfile` |
| `setLightbarColor(hex)` | Converts hex to RGB, calls `set_lightbar` |
| `applyTriggerEffect(trigger)` | Calls `set_trigger_effect` |
| `testRumble()` | Calls `test_rumble` |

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
- `.setting-group`, `.setting-item`: Settings forms
- `.mapping-grid`, `.mapping-item`: Button mapping grid
- `.color-picker`, `.color-preset`: Lightbar color controls

### Things to Know

- **No framework**: Pure vanilla JavaScript, no React/Vue/etc.
- **Tauri API v2**: Uses `window.__TAURI__.core.invoke()` not the v1 API.
- **Range slider values**: Sliders update adjacent `<span>` elements with current value.
- **Profile UI sync**: `updateUIFromProfile()` and `updateProfileFromUI()` keep form state and `currentProfile` in sync.

Created and maintained by Nori.
