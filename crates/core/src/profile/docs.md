# Noridoc: Profile Module

Path: @/crates/core/src/profile

### Overview

The profile module manages user configuration for controller behavior. It defines the complete `Profile` structure including button remapping, stick settings (deadzones, curves, sensitivity), trigger settings, LED configuration, and adaptive trigger presets.

### How it fits into the larger codebase

Profiles are the central configuration mechanism:

```
@/tauri-app (UI)
    |
    | IPC: get_profiles, set_active_profile, save_profile
    v
Profile (JSON serializable)
    |
    v
@/crates/core/src/service (ControllerSession)
    |
    | session.process(raw_state)
    v
ProcessedState (deadzone/curve/mapping applied)
```

The `Profile` type is used by:
- `@/tauri-app/src-tauri/src/lib.rs`: `AppState.profiles` stores available profiles, IPC commands manipulate them
- `@/crates/core/src/service`: `ControllerSession` holds the active profile for input processing

### Core Implementation

**Files:**
| File | Purpose |
|------|---------|
| `mod.rs` | Module declaration, re-exports |
| `mapping.rs` | Button/stick mapping types |
| `settings.rs` | Profile struct and settings types |

**Button Mapping (`mapping.rs`):**

`ButtonAction` enum:
- `Button { target: VirtualButton }` - Direct mapping to Xbox button
- `None` - Disable the button
- `Toggle { target }` - Press to hold, press again to release
- `Turbo { target, rate }` - Rapid fire at specified Hz
- `Macro { name }` - Named macro sequence

`ButtonMapping` struct has fields for each PlayStation button (cross, circle, square, triangle, l1, r1, etc.) with default PS-to-Xbox mapping:
- Cross -> A, Circle -> B, Square -> X, Triangle -> Y
- Share -> Back, Options -> Start, PS -> Guide

`StickMapping` struct for axis manipulation:
- `invert_left_x/y`, `invert_right_x/y`: Axis inversion
- `swap_sticks`: Exchange left and right sticks

**Stick Settings (`settings.rs`):**

`StickCurve` enum:
| Curve | Exponent | Behavior |
|-------|----------|----------|
| Linear | 1.0 | 1:1 response |
| Enhanced | 1.5 | More precision at low values |
| Aggressive | 2.0 | Even more precision at low values |
| Instant | 0.7 | Faster response at low values |
| Custom | user-defined | Custom exponential |

`DeadzoneShape` enum: Circle (most common), Square, Cross (per-axis)

`StickSettings` struct:
- `deadzone`: Inner deadzone (0.0-1.0, default 0.1)
- `anti_deadzone`: Outer limit (0.0-1.0, default 1.0)
- `deadzone_shape`: Shape of deadzone region
- `curve`: Response curve
- `sensitivity`: Multiplier (default 1.0)

**Trigger Settings:**
- `deadzone`: Minimum activation threshold (0-255)
- `max_output`: Maximum output value (0-255)
- `sensitivity`: Multiplier
- `hair_trigger`: Boolean for instant full-press mode
- `hair_trigger_threshold`: Threshold for hair trigger

**Profile Presets:**
- `Profile::default()`: Standard settings
- `Profile::fps_preset()`: FPS-optimized with hair triggers, weapon effect on R2
- `Profile::racing_preset()`: Racing-optimized with vibration triggers

### Things to Know

- **JSON serialization**: All types derive `Serialize`/`Deserialize` with `serde(default)` on optional fields, enabling partial profile JSON that fills missing fields with defaults.
- **Deadzone shapes matter**: Circle deadzone is calculated as `sqrt(x^2 + y^2)`, Square as `max(|x|, |y|)`, Cross applies deadzone independently to each axis.
- **Curve application**: The curve transforms the rescaled magnitude using `value.pow(exponent)`, preserving the sign.
- **Stick value processing order**: 1) Normalize to -1.0 to 1.0, 2) Calculate magnitude for deadzone check, 3) Rescale from deadzone to anti-deadzone, 4) Apply curve, 5) Apply sensitivity, 6) Convert back to i8.

Created and maintained by Nori.
