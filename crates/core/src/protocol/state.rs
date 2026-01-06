//! Unified controller state representation

use serde::{Deserialize, Serialize};

/// Unified controller state that works across DS4/DualSense
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ControllerState {
    // Face buttons
    pub cross: bool,
    pub circle: bool,
    pub square: bool,
    pub triangle: bool,

    // D-pad
    pub dpad_up: bool,
    pub dpad_down: bool,
    pub dpad_left: bool,
    pub dpad_right: bool,

    // Shoulder buttons
    pub l1: bool,
    pub r1: bool,
    pub l2_button: bool,
    pub r2_button: bool,

    // Triggers (analog 0-255)
    pub l2: u8,
    pub r2: u8,

    // Thumbstick buttons
    pub l3: bool,
    pub r3: bool,

    // Menu buttons
    pub share: bool,   // "Create" on DualSense
    pub options: bool,
    pub ps: bool,
    pub touchpad_click: bool,
    pub mute: bool, // DualSense only

    // Left stick (-128 to 127, center = 0)
    pub left_stick_x: i8,
    pub left_stick_y: i8,

    // Right stick (-128 to 127, center = 0)
    pub right_stick_x: i8,
    pub right_stick_y: i8,

    // Touchpad (two touch points)
    pub touch1_active: bool,
    pub touch1_x: u16,
    pub touch1_y: u16,
    pub touch2_active: bool,
    pub touch2_x: u16,
    pub touch2_y: u16,

    // Motion sensors
    pub gyro_x: i16,
    pub gyro_y: i16,
    pub gyro_z: i16,
    pub accel_x: i16,
    pub accel_y: i16,
    pub accel_z: i16,

    // Battery
    pub battery_level: u8,    // 0-100 percentage
    pub battery_charging: bool,

    // Adaptive trigger feedback (DualSense only)
    pub left_trigger_feedback: u8,
    pub right_trigger_feedback: u8,
}
