# Noridoc: Protocol Module

Path: @/crates/core/src/protocol

### Overview

The protocol module contains parsers for PlayStation controller HID input reports. It defines the unified `ControllerState` type and provides parsing functions for both DualShock 4 (DS4) and DualSense USB reports.

### How it fits into the larger codebase

This module transforms raw HID bytes into structured input state:

```
Raw HID Report (64 bytes)
         |
         v
+-------------------+      +-----------------+
| parse_ds4_usb_    |  OR  | parse_dualsense |
| report()          |      | _usb_report()   |
+--------+----------+      +--------+--------+
         |                          |
         +------------+-------------+
                      |
                      v
              ControllerState
                      |
                      v
            @/crates/core/src/service (ProcessedState)
                      |
                      v
            @/crates/vigem (Xbox360State)
```

The `ControllerState` is consumed by:
- `@/crates/core/src/service` for profile processing
- `@/crates/vigem` for Xbox 360 conversion

### Core Implementation

**Files:**
| File | Purpose |
|------|---------|
| `mod.rs` | Module declaration, re-exports `ControllerState` |
| `state.rs` | `ControllerState` struct definition |
| `ds4.rs` | DualShock 4 USB report parser |
| `dualsense.rs` | DualSense USB report parser |

**ControllerState fields:**
- Face buttons: `cross`, `circle`, `square`, `triangle`
- D-pad: `dpad_up`, `dpad_down`, `dpad_left`, `dpad_right`
- Shoulders: `l1`, `r1`, `l2_button`, `r2_button`
- Triggers: `l2` (0-255), `r2` (0-255)
- Sticks: `left_stick_x/y`, `right_stick_x/y` (i8, -128 to 127)
- Menu: `share`, `options`, `ps`, `touchpad_click`, `mute`
- Touchpad: `touch1_active/x/y`, `touch2_active/x/y`
- Motion: `gyro_x/y/z`, `accel_x/y/z` (i16)
- Battery: `battery_level`, `battery_charging`
- DualSense-specific: `left/right_trigger_feedback`, `mute`

**D-pad encoding:**
Both DS4 and DualSense encode D-pad as a 4-bit value in the lower nibble:
| Value | Direction |
|-------|-----------|
| 0 | Up |
| 1 | Up-Right |
| 2 | Right |
| 3 | Down-Right |
| 4 | Down |
| 5 | Down-Left |
| 6 | Left |
| 7 | Up-Left |
| 8+ | Neutral |

### Things to Know

- **Stick conversion**: Raw USB reports use 0-255 (128 = center). The parsers convert to -128 to 127 (0 = center) via `(raw - 128) as i8`.
- **Report ID validation**: Both parsers check byte 0 for report ID 0x01 and reject invalid reports.
- **Report size**: Both parsers require exactly 64 bytes minimum. Shorter reports return `ReportTooShort` error.
- **Button byte layout differs**: DS4 has triggers at bytes 8-9 after buttons; DualSense has triggers at bytes 5-6 before buttons.
- **Touchpad and motion not yet parsed**: The parsers populate stick, button, and trigger fields but leave touchpad and motion as default values (marked for future implementation).

Created and maintained by Nori.
