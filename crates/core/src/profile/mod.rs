//! Controller profile management
//!
//! This module handles profile configuration including:
//! - Button remapping
//! - Stick curves and deadzones
//! - Trigger settings
//! - LED configuration
//! - Adaptive trigger presets

mod mapping;
mod settings;

pub use mapping::{ButtonAction, ButtonMapping, PhysicalButton, StickMapping, VirtualButton};
pub use settings::{
    DeadzoneShape, Profile, ProfileError, StickCurve, StickSettings, TriggerSettings,
};
