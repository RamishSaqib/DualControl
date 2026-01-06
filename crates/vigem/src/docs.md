# Noridoc: ViGEm Source

Path: @/crates/vigem/src

### Overview

Source directory for the dualcontrol-vigem crate containing the ViGEmBus wrapper and Xbox 360 controller emulation implementation.

### How it fits into the larger codebase

The source consists of two files that work together:

| File | Purpose |
|------|---------|
| `lib.rs` | Crate entry point, `VigemBus` connection management |
| `xbox360.rs` | `VirtualXbox360` controller, `Xbox360State`, PlayStation-to-Xbox conversion |

The `lib.rs` re-exports from `xbox360.rs` for a flat public API:
```rust
use dualcontrol_vigem::{VigemBus, VirtualXbox360, Xbox360State};
```

### Core Implementation

**lib.rs:**
- `VigemBus`: Wraps `vigem_client::Client`
- Error handling: Detects driver-not-installed vs other connection failures
- Logging: Uses `tracing::info!()` for connection/disconnection events

**xbox360.rs:**
- `Xbox360State`: Mirrors Xbox controller inputs
- `to_xgamepad()`: Converts to `vigem_client::XGamepad` using bitwise button flags
- `From<&ControllerState>`: Implements PlayStation-to-Xbox conversion
- `VirtualXbox360`: Wraps `vigem_client::Xbox360Wired<Client>`

### Things to Know

- The crate depends on `dualcontrol-core` for the `ControllerState` type used in conversion.
- Button flags are combined using bitwise OR into `XButtons { raw: u16 }`.
- The `VirtualXbox360::Drop` implementation auto-unplugs the virtual controller.

Created and maintained by Nori.
