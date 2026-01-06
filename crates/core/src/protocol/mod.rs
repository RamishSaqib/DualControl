//! Controller protocol parsing
//!
//! This module contains parsers for DS4 and DualSense HID reports.

pub mod ds4;
pub mod dualsense;
pub mod state;

pub use state::ControllerState;
