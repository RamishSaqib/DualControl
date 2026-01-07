//! Virtual Xbox 360 controller implementation

use dualcontrol_core::{ButtonAction, ButtonMapping, ControllerState, VirtualButton};
use thiserror::Error;
use vigem_client::{Client, TargetId, XButtons, XGamepad, Xbox360Wired};

/// Errors that can occur with Xbox 360 controller emulation
#[derive(Error, Debug)]
pub enum Xbox360Error {
    #[error("Failed to create virtual controller: {0}")]
    CreationFailed(String),
    #[error("Failed to plugin controller: {0}")]
    PluginFailed(String),
    #[error("Controller not ready")]
    NotReady,
    #[error("Failed to update controller state: {0}")]
    UpdateFailed(String),
}

/// Xbox 360 controller state for input updates
#[derive(Debug, Clone, Default)]
pub struct Xbox360State {
    // Face buttons
    pub a: bool,
    pub b: bool,
    pub x: bool,
    pub y: bool,

    // D-pad
    pub dpad_up: bool,
    pub dpad_down: bool,
    pub dpad_left: bool,
    pub dpad_right: bool,

    // Shoulder buttons
    pub lb: bool,
    pub rb: bool,

    // Triggers (0-255)
    pub lt: u8,
    pub rt: u8,

    // Thumbstick buttons
    pub ls: bool,
    pub rs: bool,

    // Menu buttons
    pub start: bool,
    pub back: bool,
    pub guide: bool,

    // Thumbsticks (-32768 to 32767)
    pub left_stick_x: i16,
    pub left_stick_y: i16,
    pub right_stick_x: i16,
    pub right_stick_y: i16,
}

impl Xbox360State {
    /// Create Xbox360State from ControllerState using profile button mappings
    ///
    /// This applies the ButtonMapping from the profile instead of using
    /// hardcoded PlayStation → Xbox button conversions.
    pub fn from_mapped(ps: &ControllerState, mapping: &ButtonMapping) -> Self {
        let mut state = Self::default();

        // Apply each button mapping
        Self::apply_button(&mut state, &mapping.cross, ps.cross);
        Self::apply_button(&mut state, &mapping.circle, ps.circle);
        Self::apply_button(&mut state, &mapping.square, ps.square);
        Self::apply_button(&mut state, &mapping.triangle, ps.triangle);
        Self::apply_button(&mut state, &mapping.l1, ps.l1);
        Self::apply_button(&mut state, &mapping.r1, ps.r1);
        Self::apply_button(&mut state, &mapping.l3, ps.l3);
        Self::apply_button(&mut state, &mapping.r3, ps.r3);
        Self::apply_button(&mut state, &mapping.dpad_up, ps.dpad_up);
        Self::apply_button(&mut state, &mapping.dpad_down, ps.dpad_down);
        Self::apply_button(&mut state, &mapping.dpad_left, ps.dpad_left);
        Self::apply_button(&mut state, &mapping.dpad_right, ps.dpad_right);
        Self::apply_button(&mut state, &mapping.share, ps.share);
        Self::apply_button(&mut state, &mapping.options, ps.options);
        Self::apply_button(&mut state, &mapping.ps, ps.ps);
        Self::apply_button(&mut state, &mapping.touchpad, ps.touchpad_click);

        // L2/R2 digital button mapping (for button actions)
        // The actual trigger value is set separately
        Self::apply_button(&mut state, &mapping.l2, ps.l2 > 128);
        Self::apply_button(&mut state, &mapping.r2, ps.r2 > 128);

        // Set analog values (triggers and sticks)
        state.lt = ps.l2;
        state.rt = ps.r2;
        state.left_stick_x = Self::stick_i8_to_i16(ps.left_stick_x);
        state.left_stick_y = Self::stick_i8_to_i16(-ps.left_stick_y); // Y is inverted
        state.right_stick_x = Self::stick_i8_to_i16(ps.right_stick_x);
        state.right_stick_y = Self::stick_i8_to_i16(-ps.right_stick_y); // Y is inverted

        state
    }

    /// Apply a button action to the state
    fn apply_button(state: &mut Self, action: &ButtonAction, pressed: bool) {
        if !pressed {
            return;
        }

        match action {
            ButtonAction::Button { target } => {
                Self::set_virtual_button(state, *target, true);
            }
            ButtonAction::None => {
                // Button is disabled, do nothing
            }
            ButtonAction::Toggle { target } => {
                // Toggle requires session state - for now treat as simple button
                // Full toggle implementation requires ButtonActionState
                Self::set_virtual_button(state, *target, true);
            }
            ButtonAction::Turbo { target, rate: _ } => {
                // Turbo requires timing state - for now treat as simple button
                // Full turbo implementation requires ButtonActionState with timing
                Self::set_virtual_button(state, *target, true);
            }
            ButtonAction::Macro { name: _ } => {
                // Macros not implemented yet
            }
        }
    }

    /// Set a virtual button to the given value
    fn set_virtual_button(state: &mut Self, button: VirtualButton, value: bool) {
        match button {
            VirtualButton::A => state.a = value,
            VirtualButton::B => state.b = value,
            VirtualButton::X => state.x = value,
            VirtualButton::Y => state.y = value,
            VirtualButton::LB => state.lb = value,
            VirtualButton::RB => state.rb = value,
            VirtualButton::LT => {
                // LT as button sets trigger to max
                if value {
                    state.lt = 255;
                }
            }
            VirtualButton::RT => {
                // RT as button sets trigger to max
                if value {
                    state.rt = 255;
                }
            }
            VirtualButton::LS => state.ls = value,
            VirtualButton::RS => state.rs = value,
            VirtualButton::DpadUp => state.dpad_up = value,
            VirtualButton::DpadDown => state.dpad_down = value,
            VirtualButton::DpadLeft => state.dpad_left = value,
            VirtualButton::DpadRight => state.dpad_right = value,
            VirtualButton::Back => state.back = value,
            VirtualButton::Start => state.start = value,
            VirtualButton::Guide => state.guide = value,
        }
    }

    /// Convert to vigem-client's XGamepad format
    fn to_xgamepad(&self) -> XGamepad {
        let mut raw: u16 = 0;

        // Face buttons - use bitwise OR to set flags
        if self.a {
            raw |= XButtons::A;
        }
        if self.b {
            raw |= XButtons::B;
        }
        if self.x {
            raw |= XButtons::X;
        }
        if self.y {
            raw |= XButtons::Y;
        }

        // D-pad
        if self.dpad_up {
            raw |= XButtons::UP;
        }
        if self.dpad_down {
            raw |= XButtons::DOWN;
        }
        if self.dpad_left {
            raw |= XButtons::LEFT;
        }
        if self.dpad_right {
            raw |= XButtons::RIGHT;
        }

        // Shoulder buttons
        if self.lb {
            raw |= XButtons::LB;
        }
        if self.rb {
            raw |= XButtons::RB;
        }

        // Thumbstick buttons
        if self.ls {
            raw |= XButtons::LTHUMB;
        }
        if self.rs {
            raw |= XButtons::RTHUMB;
        }

        // Menu buttons
        if self.start {
            raw |= XButtons::START;
        }
        if self.back {
            raw |= XButtons::BACK;
        }
        if self.guide {
            raw |= XButtons::GUIDE;
        }

        XGamepad {
            buttons: XButtons { raw },
            left_trigger: self.lt,
            right_trigger: self.rt,
            thumb_lx: self.left_stick_x,
            thumb_ly: self.left_stick_y,
            thumb_rx: self.right_stick_x,
            thumb_ry: self.right_stick_y,
        }
    }

    /// Convert an i8 stick value (-128 to 127) to i16 (-32768 to 32767)
    pub fn stick_i8_to_i16(value: i8) -> i16 {
        // Scale from [-128, 127] to [-32768, 32767]
        if value >= 0 {
            (value as i16) * 258 // 127 * 258 = 32766
        } else {
            (value as i16) * 256 // -128 * 256 = -32768
        }
    }
}

impl From<&ControllerState> for Xbox360State {
    /// Convert a PlayStation ControllerState to Xbox 360 format
    ///
    /// Button mapping:
    /// - Cross → A
    /// - Circle → B
    /// - Square → X
    /// - Triangle → Y
    /// - L1 → LB
    /// - R1 → RB
    /// - Share → Back
    /// - Options → Start
    /// - PS → Guide
    fn from(ps: &ControllerState) -> Self {
        Self {
            // Face buttons (PlayStation → Xbox mapping)
            a: ps.cross,
            b: ps.circle,
            x: ps.square,
            y: ps.triangle,

            // D-pad (same)
            dpad_up: ps.dpad_up,
            dpad_down: ps.dpad_down,
            dpad_left: ps.dpad_left,
            dpad_right: ps.dpad_right,

            // Shoulder buttons
            lb: ps.l1,
            rb: ps.r1,

            // Triggers (same 0-255 range)
            lt: ps.l2,
            rt: ps.r2,

            // Thumbstick buttons
            ls: ps.l3,
            rs: ps.r3,

            // Menu buttons
            start: ps.options,
            back: ps.share,
            guide: ps.ps,

            // Sticks (convert from i8 to i16)
            left_stick_x: Self::stick_i8_to_i16(ps.left_stick_x),
            left_stick_y: Self::stick_i8_to_i16(-ps.left_stick_y), // Y is inverted
            right_stick_x: Self::stick_i8_to_i16(ps.right_stick_x),
            right_stick_y: Self::stick_i8_to_i16(-ps.right_stick_y), // Y is inverted
        }
    }
}

impl From<ControllerState> for Xbox360State {
    fn from(ps: ControllerState) -> Self {
        Self::from(&ps)
    }
}

/// A virtual Xbox 360 controller
pub struct VirtualXbox360 {
    target: Xbox360Wired<Client>,
}

impl VirtualXbox360 {
    /// Create a new virtual Xbox 360 controller
    pub fn new(client: Client) -> Result<Self, Xbox360Error> {
        let id = TargetId::XBOX360_WIRED;
        let mut target = Xbox360Wired::new(client, id);

        // Plugin the controller
        target
            .plugin()
            .map_err(|e| Xbox360Error::PluginFailed(format!("{:?}", e)))?;

        // Wait for it to be ready
        target
            .wait_ready()
            .map_err(|e| Xbox360Error::CreationFailed(format!("{:?}", e)))?;

        tracing::info!("Virtual Xbox 360 controller created and ready");
        Ok(Self { target })
    }

    /// Update the controller state
    pub fn update(&mut self, state: &Xbox360State) -> Result<(), Xbox360Error> {
        let gamepad = state.to_xgamepad();
        self.target
            .update(&gamepad)
            .map_err(|e| Xbox360Error::UpdateFailed(format!("{:?}", e)))
    }
}

impl Drop for VirtualXbox360 {
    fn drop(&mut self) {
        // The Xbox360Wired will unplug itself on drop
        tracing::info!("Virtual Xbox 360 controller unplugged");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Check if a button flag is set in XButtons
    fn has_button(buttons: &XButtons, flag: u16) -> bool {
        (buttons.raw & flag) != 0
    }

    #[test]
    fn test_xbox360_state_default_is_neutral() {
        let state = Xbox360State::default();

        // All buttons should be unpressed
        assert!(!state.a);
        assert!(!state.b);
        assert!(!state.x);
        assert!(!state.y);
        assert!(!state.dpad_up);
        assert!(!state.dpad_down);
        assert!(!state.dpad_left);
        assert!(!state.dpad_right);
        assert!(!state.lb);
        assert!(!state.rb);
        assert!(!state.ls);
        assert!(!state.rs);
        assert!(!state.start);
        assert!(!state.back);
        assert!(!state.guide);

        // Triggers should be zero
        assert_eq!(state.lt, 0);
        assert_eq!(state.rt, 0);

        // Sticks should be centered
        assert_eq!(state.left_stick_x, 0);
        assert_eq!(state.left_stick_y, 0);
        assert_eq!(state.right_stick_x, 0);
        assert_eq!(state.right_stick_y, 0);
    }

    #[test]
    fn test_stick_i8_to_i16_center() {
        // Center (0) should map to 0
        assert_eq!(Xbox360State::stick_i8_to_i16(0), 0);
    }

    #[test]
    fn test_stick_i8_to_i16_max() {
        // Max (127) should map close to 32767
        let result = Xbox360State::stick_i8_to_i16(127);
        assert!(result > 32000);
        assert_eq!(result, 32766); // 127 * 258 = 32766
    }

    #[test]
    fn test_stick_i8_to_i16_min() {
        // Min (-128) should map to -32768
        assert_eq!(Xbox360State::stick_i8_to_i16(-128), -32768);
    }

    #[test]
    fn test_to_xgamepad_buttons() {
        let mut state = Xbox360State::default();
        state.a = true;
        state.b = true;
        state.x = true;
        state.y = true;
        state.lb = true;
        state.rb = true;

        let gamepad = state.to_xgamepad();

        // Verify buttons are set
        assert!(has_button(&gamepad.buttons, XButtons::A));
        assert!(has_button(&gamepad.buttons, XButtons::B));
        assert!(has_button(&gamepad.buttons, XButtons::X));
        assert!(has_button(&gamepad.buttons, XButtons::Y));
        assert!(has_button(&gamepad.buttons, XButtons::LB));
        assert!(has_button(&gamepad.buttons, XButtons::RB));
    }

    #[test]
    fn test_to_xgamepad_triggers() {
        let mut state = Xbox360State::default();
        state.lt = 128;
        state.rt = 255;

        let gamepad = state.to_xgamepad();

        assert_eq!(gamepad.left_trigger, 128);
        assert_eq!(gamepad.right_trigger, 255);
    }

    #[test]
    fn test_to_xgamepad_sticks() {
        let mut state = Xbox360State::default();
        state.left_stick_x = -10000;
        state.left_stick_y = 10000;
        state.right_stick_x = 20000;
        state.right_stick_y = -20000;

        let gamepad = state.to_xgamepad();

        assert_eq!(gamepad.thumb_lx, -10000);
        assert_eq!(gamepad.thumb_ly, 10000);
        assert_eq!(gamepad.thumb_rx, 20000);
        assert_eq!(gamepad.thumb_ry, -20000);
    }

    #[test]
    fn test_to_xgamepad_dpad() {
        let mut state = Xbox360State::default();
        state.dpad_up = true;
        state.dpad_right = true;

        let gamepad = state.to_xgamepad();

        assert!(has_button(&gamepad.buttons, XButtons::UP));
        assert!(has_button(&gamepad.buttons, XButtons::RIGHT));
        assert!(!has_button(&gamepad.buttons, XButtons::DOWN));
        assert!(!has_button(&gamepad.buttons, XButtons::LEFT));
    }

    #[test]
    fn test_to_xgamepad_menu_buttons() {
        let mut state = Xbox360State::default();
        state.start = true;
        state.back = true;
        state.guide = true;

        let gamepad = state.to_xgamepad();

        assert!(has_button(&gamepad.buttons, XButtons::START));
        assert!(has_button(&gamepad.buttons, XButtons::BACK));
        assert!(has_button(&gamepad.buttons, XButtons::GUIDE));
    }

    #[test]
    fn test_from_controller_state_face_buttons() {
        // Test PlayStation to Xbox button mapping
        let mut ps = ControllerState::default();
        ps.cross = true;
        ps.circle = true;
        ps.square = true;
        ps.triangle = true;

        let xbox = Xbox360State::from(&ps);

        assert!(xbox.a); // Cross → A
        assert!(xbox.b); // Circle → B
        assert!(xbox.x); // Square → X
        assert!(xbox.y); // Triangle → Y
    }

    #[test]
    fn test_from_controller_state_shoulder_buttons() {
        let mut ps = ControllerState::default();
        ps.l1 = true;
        ps.r1 = true;

        let xbox = Xbox360State::from(&ps);

        assert!(xbox.lb); // L1 → LB
        assert!(xbox.rb); // R1 → RB
    }

    #[test]
    fn test_from_controller_state_triggers() {
        let mut ps = ControllerState::default();
        ps.l2 = 100;
        ps.r2 = 200;

        let xbox = Xbox360State::from(&ps);

        assert_eq!(xbox.lt, 100);
        assert_eq!(xbox.rt, 200);
    }

    #[test]
    fn test_from_controller_state_menu_buttons() {
        let mut ps = ControllerState::default();
        ps.share = true;
        ps.options = true;
        ps.ps = true;

        let xbox = Xbox360State::from(&ps);

        assert!(xbox.back); // Share → Back
        assert!(xbox.start); // Options → Start
        assert!(xbox.guide); // PS → Guide
    }

    #[test]
    fn test_from_controller_state_sticks() {
        let mut ps = ControllerState::default();
        ps.left_stick_x = 64; // Half right
        ps.left_stick_y = -64; // Half up (will be inverted)
        ps.right_stick_x = -64; // Half left
        ps.right_stick_y = 64; // Half down (will be inverted)

        let xbox = Xbox360State::from(&ps);

        // X axis should be scaled from i8 to i16
        assert!(xbox.left_stick_x > 0);
        assert!(xbox.right_stick_x < 0);

        // Y axis should be inverted and scaled
        assert!(xbox.left_stick_y > 0); // -64 inverted = 64, then scaled
        assert!(xbox.right_stick_y < 0); // 64 inverted = -64, then scaled
    }

    #[test]
    fn test_from_controller_state_thumbstick_buttons() {
        let mut ps = ControllerState::default();
        ps.l3 = true;
        ps.r3 = true;

        let xbox = Xbox360State::from(&ps);

        assert!(xbox.ls);
        assert!(xbox.rs);
    }

    #[test]
    fn test_from_controller_state_dpad() {
        let mut ps = ControllerState::default();
        ps.dpad_up = true;
        ps.dpad_right = true;

        let xbox = Xbox360State::from(&ps);

        assert!(xbox.dpad_up);
        assert!(xbox.dpad_right);
        assert!(!xbox.dpad_down);
        assert!(!xbox.dpad_left);
    }

    // ========== from_mapped Tests ==========

    #[test]
    fn test_from_mapped_default_mapping() {
        // Default ButtonMapping should produce same result as From<&ControllerState>
        let mut ps = ControllerState::default();
        ps.cross = true;
        ps.circle = true;

        let mapping = ButtonMapping::default();
        let xbox = Xbox360State::from_mapped(&ps, &mapping);

        assert!(xbox.a); // Cross → A (default mapping)
        assert!(xbox.b); // Circle → B (default mapping)
    }

    #[test]
    fn test_from_mapped_swapped_buttons() {
        // Swap cross and circle mappings
        let mut mapping = ButtonMapping::default();
        mapping.cross = ButtonAction::Button {
            target: VirtualButton::B,
        };
        mapping.circle = ButtonAction::Button {
            target: VirtualButton::A,
        };

        let mut ps = ControllerState::default();
        ps.cross = true;

        let xbox = Xbox360State::from_mapped(&ps, &mapping);

        assert!(!xbox.a); // Cross is now mapped to B
        assert!(xbox.b); // Cross pressed, mapped to B
    }

    #[test]
    fn test_from_mapped_disabled_button() {
        let mut mapping = ButtonMapping::default();
        mapping.cross = ButtonAction::None; // Disable cross

        let mut ps = ControllerState::default();
        ps.cross = true;

        let xbox = Xbox360State::from_mapped(&ps, &mapping);

        // Cross is disabled, so A should not be pressed
        assert!(!xbox.a);
    }

    #[test]
    fn test_from_mapped_dpad() {
        let mut ps = ControllerState::default();
        ps.dpad_up = true;
        ps.dpad_right = true;

        let mapping = ButtonMapping::default();
        let xbox = Xbox360State::from_mapped(&ps, &mapping);

        assert!(xbox.dpad_up);
        assert!(xbox.dpad_right);
        assert!(!xbox.dpad_down);
        assert!(!xbox.dpad_left);
    }

    #[test]
    fn test_from_mapped_triggers_analog() {
        let mut ps = ControllerState::default();
        ps.l2 = 100;
        ps.r2 = 200;

        let mapping = ButtonMapping::default();
        let xbox = Xbox360State::from_mapped(&ps, &mapping);

        // Analog values should be preserved
        assert_eq!(xbox.lt, 100);
        assert_eq!(xbox.rt, 200);
    }

    #[test]
    fn test_from_mapped_sticks() {
        let mut ps = ControllerState::default();
        ps.left_stick_x = 64;
        ps.left_stick_y = -64;

        let mapping = ButtonMapping::default();
        let xbox = Xbox360State::from_mapped(&ps, &mapping);

        // Sticks should be converted from i8 to i16
        assert!(xbox.left_stick_x > 0);
        assert!(xbox.left_stick_y > 0); // Y inverted: -64 → +64
    }

    #[test]
    fn test_from_mapped_button_to_different_target() {
        // Map triangle to back button
        let mut mapping = ButtonMapping::default();
        mapping.triangle = ButtonAction::Button {
            target: VirtualButton::Back,
        };

        let mut ps = ControllerState::default();
        ps.triangle = true;

        let xbox = Xbox360State::from_mapped(&ps, &mapping);

        assert!(!xbox.y); // Triangle NOT mapped to Y
        assert!(xbox.back); // Triangle mapped to Back
    }

    #[test]
    fn test_from_mapped_multiple_buttons_same_target() {
        // Map both cross and circle to A
        let mut mapping = ButtonMapping::default();
        mapping.cross = ButtonAction::Button {
            target: VirtualButton::A,
        };
        mapping.circle = ButtonAction::Button {
            target: VirtualButton::A,
        };

        let mut ps = ControllerState::default();
        ps.circle = true; // Only circle pressed

        let xbox = Xbox360State::from_mapped(&ps, &mapping);

        assert!(xbox.a); // Circle triggers A
    }

    #[test]
    fn test_set_virtual_button_lt_as_button() {
        let mut state = Xbox360State::default();
        Xbox360State::set_virtual_button(&mut state, VirtualButton::LT, true);

        // LT as button should set trigger to max
        assert_eq!(state.lt, 255);
    }

    #[test]
    fn test_set_virtual_button_rt_as_button() {
        let mut state = Xbox360State::default();
        Xbox360State::set_virtual_button(&mut state, VirtualButton::RT, true);

        // RT as button should set trigger to max
        assert_eq!(state.rt, 255);
    }
}
