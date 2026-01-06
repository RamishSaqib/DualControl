# Noridoc: Output Module

Path: @/crates/core/src/output

### Overview

The output module handles DualSense controller output features: adaptive triggers, lightbar LEDs, player indicator LEDs, mute LED, and haptic rumble. It generates the 48-byte USB output reports sent to the controller.

### How it fits into the larger codebase

This module provides output types used by:
- `@/tauri-app/src-tauri/src/lib.rs`: IPC commands like `set_lightbar()`, `set_trigger_effect()`, `test_rumble()`
- `@/crates/core/src/profile/settings.rs`: `LedSettings` and `AdaptiveTriggerSettings` store these types in profiles

The output flow:
```
Tauri IPC Command
        |
        v
DualSenseOutput::build_usb_report()
        |
        v
[u8; 48] USB Output Report
        |
        v
HID Write to Controller
```

### Core Implementation

**Files:**
| File | Purpose |
|------|---------|
| `mod.rs` | Module declaration, re-exports types from dualsense.rs |
| `dualsense.rs` | Full DualSense output report implementation |

**Key types:**

`AdaptiveTriggerEffect` - Enum with variants:
| Variant | Parameters | Mode Byte |
|---------|------------|-----------|
| Off | - | 0x05 |
| Feedback | position (0-9), strength (1-8) | 0x21 |
| Weapon | start (2-7), end, strength | 0x25 |
| Bow | start, end, strength, snap_force | 0x22 |
| Vibration | position, amplitude, frequency | 0x26 |
| Galloping | start, end, first_foot, second_foot, frequency | 0x23 |
| Machine | start, end, strength_a, strength_b, frequency, period | 0x27 |

`DualSenseOutput` - Builder pattern for complete output configuration:
- `rumble_left/right`: 0-255 motor intensity
- `right_trigger/left_trigger`: `AdaptiveTriggerEffect`
- `lightbar`: `LightbarColor` (RGB)
- `player_leds`: `PlayerLeds` (5-bit bitmask)
- `mute_led`: `MuteLedMode` (Off/On/Breathing)

**USB Output Report Layout (48 bytes):**
| Bytes | Content |
|-------|---------|
| 0 | Report ID (0x02) |
| 1-2 | Valid flags (feature enable bits) |
| 3-4 | Rumble motors (right, left) |
| 5-10 | Audio control |
| 11-21 | Right trigger effect (11 bytes) |
| 22-32 | Left trigger effect (11 bytes) |
| 33-43 | Various control |
| 44 | Player LEDs |
| 45-47 | Lightbar RGB |

### Things to Know

- **Valid flags are critical**: Bytes 1-2 contain bitmasks that enable specific features. Without the correct flags, the controller ignores the corresponding data. The `build_usb_report()` method automatically sets flags based on which fields are non-default.
- **Trigger effect encoding**: Each 11-byte effect region starts with a mode byte followed by effect-specific parameters. The encoding varies significantly by effect type.
- **Parameter validation**: Effect methods like `AdaptiveTriggerEffect::encode()` validate parameters and return `DualSenseOutputError` for invalid values (e.g., position > 9, strength outside 1-8).
- **Player LED patterns**: The `PlayerLeds` struct provides presets for player 1-4 patterns. Player 1 is center LED (0x04), patterns expand outward for additional players.

Created and maintained by Nori.
