# Noridoc: Service Module

Path: @/crates/core/src/service

### Overview

The service module provides the runtime coordination layer that ties together input polling, profile processing, and output management. It defines the `ControllerSession` for managing active controller connections and `ProcessedState` for representing input after profile transformations.

### How it fits into the larger codebase

The service layer is the orchestration point between raw input and virtual controller output:

```
@/crates/core/src/protocol (ControllerState)
            |
            v
ControllerSession.process(raw)
            |
            +-- Applies Profile.left_stick.apply()
            +-- Applies Profile.right_stick.apply()
            +-- Applies Profile.stick_mapping.apply()
            +-- Applies Profile.left_trigger.apply()
            +-- Applies Profile.right_trigger.apply()
            |
            v
ProcessedState
            |
            v
ProcessedState.to_controller_state()
            |
            v
@/crates/vigem (Xbox360State::from())
```

### Core Implementation

**File:** `mod.rs` (single file module)

**ServiceConfig:**
Configuration for the controller service runtime:
- `poll_rate`: Hz for input polling (default 250 = 4ms interval)
- `xbox_emulation`: Enable ViGEmBus output (default true)
- `auto_reconnect`: Reconnect on disconnect (default true)

**ProcessedState:**
Result of applying profile settings to raw input:
- `raw`: Original `ControllerState`
- `left_stick`: (i8, i8) after deadzone/curve/sensitivity/mapping
- `right_stick`: (i8, i8) after deadzone/curve/sensitivity/mapping
- `left_trigger`: u8 after deadzone/sensitivity/hair-trigger
- `right_trigger`: u8 after deadzone/sensitivity/hair-trigger

The `from_raw(raw, profile)` constructor applies all transformations:
1. `profile.left_stick.apply(raw.left_stick_x, raw.left_stick_y)`
2. `profile.right_stick.apply(raw.right_stick_x, raw.right_stick_y)`
3. `profile.stick_mapping.apply(lx, ly, rx, ry)` for inversions/swaps
4. `profile.left_trigger.apply(raw.l2)`
5. `profile.right_trigger.apply(raw.r2)`

The `to_controller_state()` method produces a `ControllerState` with processed stick/trigger values for output.

**ControllerSession:**
Manages an active controller connection:
- `info`: `ControllerInfo` for the connected device
- `profile`: Current `Profile` for processing
- `last_state`: Most recent `ControllerState`
- `stats`: `SessionStats` for monitoring

Methods:
- `new(info, profile)`: Create session
- `set_profile(profile)`: Update active profile
- `process(raw) -> ProcessedState`: Apply profile to input
- `record_success(state)`: Update stats for successful poll
- `record_error()`: Update stats for failed poll
- `record_output()`: Update stats for output update

**SessionStats:**
Counters for session monitoring:
- `poll_count`: Total input polls attempted
- `success_count`: Successful reads
- `error_count`: Failed reads
- `output_count`: Virtual controller updates sent

### Things to Know

- **Button mapping not applied in ProcessedState**: The current implementation only processes sticks and triggers. Button remapping would need to be applied separately when converting to Xbox format.
- **Profile switching is immediate**: Calling `set_profile()` on a session takes effect on the next `process()` call.
- **Stats are for monitoring**: The session stats enable latency/reliability monitoring but are not used for control flow.

Created and maintained by Nori.
