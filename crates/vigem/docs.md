# Noridoc: dualcontrol-vigem

Path: @/crates/vigem

### Overview

The vigem crate provides ViGEmBus integration for Xbox 360 controller emulation on Windows. It wraps the `vigem-client` crate to create virtual Xbox 360 controllers that games recognize as native Xbox controllers.

### How it fits into the larger codebase

This crate is the Windows-specific output layer:

```
@/crates/core (ControllerState)
            |
            v
Xbox360State::from(&ControllerState)
            |
            +-- Button mapping: Cross->A, Circle->B, etc.
            +-- Stick scaling: i8 -> i16
            +-- Y-axis inversion
            |
            v
VirtualXbox360.update(&Xbox360State)
            |
            v
ViGEmBus Driver
            |
            v
Windows (virtual Xbox 360 controller)
```

The crate is used by `@/tauri-app/src-tauri/src/lib.rs` to check ViGEmBus availability (`VigemBus::is_available()`).

### Core Implementation

**Files:**
| File | Purpose |
|------|---------|
| `lib.rs` | `VigemBus` connection wrapper, re-exports |
| `xbox360.rs` | `VirtualXbox360` controller and `Xbox360State` |

**VigemBus:**
Connection to the ViGEmBus driver:
- `connect() -> Result<Self, VigemError>`: Connect to driver
- `create_xbox360(self) -> Result<VirtualXbox360, Xbox360Error>`: Create virtual controller
- `is_available() -> bool`: Static check for driver presence

**Xbox360State:**
Xbox controller state with fields:
- Face: `a`, `b`, `x`, `y`
- D-pad: `dpad_up/down/left/right`
- Shoulders: `lb`, `rb`
- Triggers: `lt`, `rt` (0-255)
- Sticks: `left_stick_x/y`, `right_stick_x/y` (i16, -32768 to 32767)
- Menu: `start`, `back`, `guide`
- Thumbsticks: `ls`, `rs`

**Button mapping (PlayStation to Xbox):**
| PlayStation | Xbox |
|-------------|------|
| Cross | A |
| Circle | B |
| Square | X |
| Triangle | Y |
| L1 | LB |
| R1 | RB |
| L3 | LS |
| R3 | RS |
| Share | Back |
| Options | Start |
| PS | Guide |

**Stick scaling:**
The `stick_i8_to_i16()` function scales from PlayStation's i8 range to Xbox's i16 range:
- Positive: `value * 258` (127 -> 32766)
- Negative: `value * 256` (-128 -> -32768)
- Y-axis is inverted during conversion (PlayStation Y-up -> Xbox Y-down)

**VirtualXbox360:**
Represents a plugged-in virtual controller:
- `new(client) -> Result<Self, Xbox360Error>`: Create and plugin
- `update(&Xbox360State) -> Result<(), Xbox360Error>`: Send state update
- `Drop`: Auto-unplugs when dropped

### Things to Know

- **Windows-only**: ViGEmBus only exists on Windows. This crate will fail to connect on other platforms.
- **Driver required**: The ViGEmBus driver must be installed. `VigemBus::connect()` returns `VigemError::DriverNotInstalled` if missing.
- **Y-axis inversion is automatic**: The `From<&ControllerState>` implementation inverts Y for both sticks: `-ps.left_stick_y` and `-ps.right_stick_y`.
- **Connection consumed**: `create_xbox360()` consumes the `VigemBus`. For multiple controllers, create separate connections.
- **Trigger pass-through**: Triggers use the same 0-255 range for both PlayStation and Xbox, so no conversion is needed.

Created and maintained by Nori.
