//! Controller output features (LEDs, haptics, adaptive triggers)
//!
//! This module handles output reports for DualSense controllers,
//! including adaptive triggers, haptic feedback, and LED control.

mod dualsense;

pub use dualsense::{
    AdaptiveTriggerEffect, DualSenseOutput, DualSenseOutputError, LightbarColor, MuteLedMode,
    PlayerLeds,
};
