//! Button and stick mapping configuration

use serde::{Deserialize, Serialize};

/// Physical buttons on a PlayStation controller
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PhysicalButton {
    Cross,
    Circle,
    Square,
    Triangle,
    L1,
    R1,
    L2,
    R2,
    L3,
    R3,
    DpadUp,
    DpadDown,
    DpadLeft,
    DpadRight,
    Share,
    Options,
    Ps,
    Touchpad,
    Mute,
}

/// Virtual/Xbox buttons for output
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VirtualButton {
    A,
    B,
    X,
    Y,
    LB,
    RB,
    LT,
    RT,
    LS,
    RS,
    DpadUp,
    DpadDown,
    DpadLeft,
    DpadRight,
    Back,
    Start,
    Guide,
}

/// Action to perform when a button is pressed
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "type")]
pub enum ButtonAction {
    /// Map to a virtual button
    Button { target: VirtualButton },

    /// No action (disable the button)
    None,

    /// Toggle a button (press once to hold, press again to release)
    Toggle { target: VirtualButton },

    /// Turbo/rapid fire mode
    Turbo {
        target: VirtualButton,
        /// Presses per second
        rate: u8,
    },

    /// Execute a macro (sequence of button presses)
    Macro { name: String },
}

impl Default for ButtonAction {
    fn default() -> Self {
        ButtonAction::None
    }
}

impl ButtonAction {
    /// Create a simple button mapping
    pub fn button(target: VirtualButton) -> Self {
        ButtonAction::Button { target }
    }

    /// Create a toggle action
    pub fn toggle(target: VirtualButton) -> Self {
        ButtonAction::Toggle { target }
    }

    /// Create a turbo action
    pub fn turbo(target: VirtualButton, rate: u8) -> Self {
        ButtonAction::Turbo { target, rate }
    }
}

/// Button mapping configuration
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ButtonMapping {
    pub cross: ButtonAction,
    pub circle: ButtonAction,
    pub square: ButtonAction,
    pub triangle: ButtonAction,
    pub l1: ButtonAction,
    pub r1: ButtonAction,
    pub l2: ButtonAction,
    pub r2: ButtonAction,
    pub l3: ButtonAction,
    pub r3: ButtonAction,
    pub dpad_up: ButtonAction,
    pub dpad_down: ButtonAction,
    pub dpad_left: ButtonAction,
    pub dpad_right: ButtonAction,
    pub share: ButtonAction,
    pub options: ButtonAction,
    pub ps: ButtonAction,
    pub touchpad: ButtonAction,
}

impl Default for ButtonMapping {
    /// Default PlayStation to Xbox mapping
    fn default() -> Self {
        Self {
            cross: ButtonAction::button(VirtualButton::A),
            circle: ButtonAction::button(VirtualButton::B),
            square: ButtonAction::button(VirtualButton::X),
            triangle: ButtonAction::button(VirtualButton::Y),
            l1: ButtonAction::button(VirtualButton::LB),
            r1: ButtonAction::button(VirtualButton::RB),
            l2: ButtonAction::button(VirtualButton::LT),
            r2: ButtonAction::button(VirtualButton::RT),
            l3: ButtonAction::button(VirtualButton::LS),
            r3: ButtonAction::button(VirtualButton::RS),
            dpad_up: ButtonAction::button(VirtualButton::DpadUp),
            dpad_down: ButtonAction::button(VirtualButton::DpadDown),
            dpad_left: ButtonAction::button(VirtualButton::DpadLeft),
            dpad_right: ButtonAction::button(VirtualButton::DpadRight),
            share: ButtonAction::button(VirtualButton::Back),
            options: ButtonAction::button(VirtualButton::Start),
            ps: ButtonAction::button(VirtualButton::Guide),
            touchpad: ButtonAction::None,
        }
    }
}

impl ButtonMapping {
    /// Create default mapping
    pub fn new() -> Self {
        Self::default()
    }

    /// Get the action for a physical button
    pub fn get_action(&self, button: PhysicalButton) -> &ButtonAction {
        match button {
            PhysicalButton::Cross => &self.cross,
            PhysicalButton::Circle => &self.circle,
            PhysicalButton::Square => &self.square,
            PhysicalButton::Triangle => &self.triangle,
            PhysicalButton::L1 => &self.l1,
            PhysicalButton::R1 => &self.r1,
            PhysicalButton::L2 => &self.l2,
            PhysicalButton::R2 => &self.r2,
            PhysicalButton::L3 => &self.l3,
            PhysicalButton::R3 => &self.r3,
            PhysicalButton::DpadUp => &self.dpad_up,
            PhysicalButton::DpadDown => &self.dpad_down,
            PhysicalButton::DpadLeft => &self.dpad_left,
            PhysicalButton::DpadRight => &self.dpad_right,
            PhysicalButton::Share => &self.share,
            PhysicalButton::Options => &self.options,
            PhysicalButton::Ps => &self.ps,
            PhysicalButton::Touchpad => &self.touchpad,
            PhysicalButton::Mute => &ButtonAction::None,
        }
    }

    /// Set the action for a physical button
    pub fn set_action(&mut self, button: PhysicalButton, action: ButtonAction) {
        match button {
            PhysicalButton::Cross => self.cross = action,
            PhysicalButton::Circle => self.circle = action,
            PhysicalButton::Square => self.square = action,
            PhysicalButton::Triangle => self.triangle = action,
            PhysicalButton::L1 => self.l1 = action,
            PhysicalButton::R1 => self.r1 = action,
            PhysicalButton::L2 => self.l2 = action,
            PhysicalButton::R2 => self.r2 = action,
            PhysicalButton::L3 => self.l3 = action,
            PhysicalButton::R3 => self.r3 = action,
            PhysicalButton::DpadUp => self.dpad_up = action,
            PhysicalButton::DpadDown => self.dpad_down = action,
            PhysicalButton::DpadLeft => self.dpad_left = action,
            PhysicalButton::DpadRight => self.dpad_right = action,
            PhysicalButton::Share => self.share = action,
            PhysicalButton::Options => self.options = action,
            PhysicalButton::Ps => self.ps = action,
            PhysicalButton::Touchpad => self.touchpad = action,
            PhysicalButton::Mute => {} // Mute button not remappable
        }
    }

    /// Swap two buttons
    pub fn swap_buttons(&mut self, a: PhysicalButton, b: PhysicalButton) {
        let action_a = self.get_action(a).clone();
        let action_b = self.get_action(b).clone();
        self.set_action(a, action_b);
        self.set_action(b, action_a);
    }
}

/// Stick axis
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StickAxis {
    LeftX,
    LeftY,
    RightX,
    RightY,
}

/// Stick mapping configuration
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StickMapping {
    /// Invert left stick X axis
    pub invert_left_x: bool,
    /// Invert left stick Y axis
    pub invert_left_y: bool,
    /// Invert right stick X axis
    pub invert_right_x: bool,
    /// Invert right stick Y axis
    pub invert_right_y: bool,
    /// Swap left and right sticks
    pub swap_sticks: bool,
}

impl Default for StickMapping {
    fn default() -> Self {
        Self {
            invert_left_x: false,
            invert_left_y: false,
            invert_right_x: false,
            invert_right_y: false,
            swap_sticks: false,
        }
    }
}

impl StickMapping {
    pub fn new() -> Self {
        Self::default()
    }

    /// Apply the mapping to stick values
    pub fn apply(&self, left_x: i8, left_y: i8, right_x: i8, right_y: i8) -> (i8, i8, i8, i8) {
        let mut lx = left_x;
        let mut ly = left_y;
        let mut rx = right_x;
        let mut ry = right_y;

        // Apply inversions
        if self.invert_left_x {
            lx = lx.saturating_neg();
        }
        if self.invert_left_y {
            ly = ly.saturating_neg();
        }
        if self.invert_right_x {
            rx = rx.saturating_neg();
        }
        if self.invert_right_y {
            ry = ry.saturating_neg();
        }

        // Swap sticks if configured
        if self.swap_sticks {
            (rx, ry, lx, ly)
        } else {
            (lx, ly, rx, ry)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ========== ButtonAction Tests ==========

    #[test]
    fn test_button_action_default_is_none() {
        assert_eq!(ButtonAction::default(), ButtonAction::None);
    }

    #[test]
    fn test_button_action_button_constructor() {
        let action = ButtonAction::button(VirtualButton::A);
        assert_eq!(
            action,
            ButtonAction::Button {
                target: VirtualButton::A
            }
        );
    }

    #[test]
    fn test_button_action_toggle_constructor() {
        let action = ButtonAction::toggle(VirtualButton::B);
        assert_eq!(
            action,
            ButtonAction::Toggle {
                target: VirtualButton::B
            }
        );
    }

    #[test]
    fn test_button_action_turbo_constructor() {
        let action = ButtonAction::turbo(VirtualButton::X, 10);
        assert_eq!(
            action,
            ButtonAction::Turbo {
                target: VirtualButton::X,
                rate: 10
            }
        );
    }

    // ========== ButtonMapping Tests ==========

    #[test]
    fn test_button_mapping_default_cross_to_a() {
        let mapping = ButtonMapping::default();
        assert_eq!(
            mapping.cross,
            ButtonAction::Button {
                target: VirtualButton::A
            }
        );
    }

    #[test]
    fn test_button_mapping_default_circle_to_b() {
        let mapping = ButtonMapping::default();
        assert_eq!(
            mapping.circle,
            ButtonAction::Button {
                target: VirtualButton::B
            }
        );
    }

    #[test]
    fn test_button_mapping_default_square_to_x() {
        let mapping = ButtonMapping::default();
        assert_eq!(
            mapping.square,
            ButtonAction::Button {
                target: VirtualButton::X
            }
        );
    }

    #[test]
    fn test_button_mapping_default_triangle_to_y() {
        let mapping = ButtonMapping::default();
        assert_eq!(
            mapping.triangle,
            ButtonAction::Button {
                target: VirtualButton::Y
            }
        );
    }

    #[test]
    fn test_button_mapping_default_touchpad_is_none() {
        let mapping = ButtonMapping::default();
        assert_eq!(mapping.touchpad, ButtonAction::None);
    }

    #[test]
    fn test_button_mapping_get_action() {
        let mapping = ButtonMapping::default();
        assert_eq!(
            mapping.get_action(PhysicalButton::Cross),
            &ButtonAction::Button {
                target: VirtualButton::A
            }
        );
    }

    #[test]
    fn test_button_mapping_set_action() {
        let mut mapping = ButtonMapping::default();
        mapping.set_action(
            PhysicalButton::Cross,
            ButtonAction::button(VirtualButton::B),
        );
        assert_eq!(
            mapping.cross,
            ButtonAction::Button {
                target: VirtualButton::B
            }
        );
    }

    #[test]
    fn test_button_mapping_swap_buttons() {
        let mut mapping = ButtonMapping::default();
        mapping.swap_buttons(PhysicalButton::Cross, PhysicalButton::Circle);

        // Cross should now be B, Circle should now be A
        assert_eq!(
            mapping.cross,
            ButtonAction::Button {
                target: VirtualButton::B
            }
        );
        assert_eq!(
            mapping.circle,
            ButtonAction::Button {
                target: VirtualButton::A
            }
        );
    }

    // ========== StickMapping Tests ==========

    #[test]
    fn test_stick_mapping_default_no_inversion() {
        let mapping = StickMapping::default();
        assert!(!mapping.invert_left_x);
        assert!(!mapping.invert_left_y);
        assert!(!mapping.invert_right_x);
        assert!(!mapping.invert_right_y);
        assert!(!mapping.swap_sticks);
    }

    #[test]
    fn test_stick_mapping_apply_no_changes() {
        let mapping = StickMapping::default();
        let (lx, ly, rx, ry) = mapping.apply(50, -30, 20, -10);
        assert_eq!((lx, ly, rx, ry), (50, -30, 20, -10));
    }

    #[test]
    fn test_stick_mapping_apply_invert_left_x() {
        let mut mapping = StickMapping::default();
        mapping.invert_left_x = true;
        let (lx, ly, rx, ry) = mapping.apply(50, -30, 20, -10);
        assert_eq!((lx, ly, rx, ry), (-50, -30, 20, -10));
    }

    #[test]
    fn test_stick_mapping_apply_invert_left_y() {
        let mut mapping = StickMapping::default();
        mapping.invert_left_y = true;
        let (lx, ly, rx, ry) = mapping.apply(50, -30, 20, -10);
        assert_eq!((lx, ly, rx, ry), (50, 30, 20, -10));
    }

    #[test]
    fn test_stick_mapping_apply_invert_right_x() {
        let mut mapping = StickMapping::default();
        mapping.invert_right_x = true;
        let (lx, ly, rx, ry) = mapping.apply(50, -30, 20, -10);
        assert_eq!((lx, ly, rx, ry), (50, -30, -20, -10));
    }

    #[test]
    fn test_stick_mapping_apply_invert_right_y() {
        let mut mapping = StickMapping::default();
        mapping.invert_right_y = true;
        let (lx, ly, rx, ry) = mapping.apply(50, -30, 20, -10);
        assert_eq!((lx, ly, rx, ry), (50, -30, 20, 10));
    }

    #[test]
    fn test_stick_mapping_apply_swap_sticks() {
        let mut mapping = StickMapping::default();
        mapping.swap_sticks = true;
        let (lx, ly, rx, ry) = mapping.apply(50, -30, 20, -10);
        // Left becomes right, right becomes left
        assert_eq!((lx, ly, rx, ry), (20, -10, 50, -30));
    }

    #[test]
    fn test_stick_mapping_apply_invert_and_swap() {
        let mut mapping = StickMapping::default();
        mapping.invert_left_y = true;
        mapping.swap_sticks = true;
        let (lx, ly, rx, ry) = mapping.apply(50, -30, 20, -10);
        // Invert left Y first (50, 30), then swap
        assert_eq!((lx, ly, rx, ry), (20, -10, 50, 30));
    }

    #[test]
    fn test_stick_mapping_apply_max_values() {
        let mapping = StickMapping {
            invert_left_x: true,
            invert_left_y: true,
            invert_right_x: true,
            invert_right_y: true,
            swap_sticks: false,
        };
        let (lx, ly, rx, ry) = mapping.apply(127, -128, 127, -128);
        assert_eq!(lx, -127);
        assert_eq!(ly, 127); // -128 negated saturates to 127
        assert_eq!(rx, -127);
        assert_eq!(ry, 127);
    }

    // ========== Serialization Tests ==========

    #[test]
    fn test_button_action_serialize_json() {
        let action = ButtonAction::button(VirtualButton::A);
        let json = serde_json::to_string(&action).unwrap();
        assert!(json.contains("\"type\":\"button\""));
        assert!(json.contains("\"target\":\"a\""));
    }

    #[test]
    fn test_button_action_deserialize_json() {
        let json = r#"{"type":"turbo","target":"x","rate":15}"#;
        let action: ButtonAction = serde_json::from_str(json).unwrap();
        assert_eq!(
            action,
            ButtonAction::Turbo {
                target: VirtualButton::X,
                rate: 15
            }
        );
    }

    #[test]
    fn test_button_mapping_roundtrip_json() {
        let mapping = ButtonMapping::default();
        let json = serde_json::to_string(&mapping).unwrap();
        let restored: ButtonMapping = serde_json::from_str(&json).unwrap();
        assert_eq!(mapping, restored);
    }

    #[test]
    fn test_stick_mapping_roundtrip_json() {
        let mapping = StickMapping {
            invert_left_x: true,
            invert_left_y: false,
            invert_right_x: false,
            invert_right_y: true,
            swap_sticks: true,
        };
        let json = serde_json::to_string(&mapping).unwrap();
        let restored: StickMapping = serde_json::from_str(&json).unwrap();
        assert_eq!(mapping, restored);
    }
}
