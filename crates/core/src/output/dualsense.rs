//! DualSense output report generation
//!
//! USB output report format (Report ID 0x02):
//! - Byte 0: Report ID (0x02)
//! - Byte 1: Valid Flag 0 (feature enable bits)
//! - Byte 2: Valid Flag 1 (feature enable bits)
//! - Bytes 3-4: Rumble motors (right/left)
//! - Bytes 5-10: Audio control
//! - Bytes 11-21: Right trigger effect (11 bytes)
//! - Bytes 22-32: Left trigger effect (11 bytes)
//! - Bytes 33-43: Various control
//! - Byte 44: Player LEDs
//! - Bytes 45-47: Lightbar RGB

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// USB output report ID for DualSense
pub const DUALSENSE_OUTPUT_REPORT_ID: u8 = 0x02;

/// USB output report size (including report ID)
pub const DUALSENSE_OUTPUT_REPORT_SIZE: usize = 48;

/// Valid Flag 0 bits
#[allow(dead_code)]
mod valid_flag0 {
    pub const ENABLE_RUMBLE_EMULATION: u8 = 0x01;
    pub const USE_RUMBLE_NOT_HAPTICS: u8 = 0x02;
    pub const ALLOW_RIGHT_TRIGGER_FFB: u8 = 0x04;
    pub const ALLOW_LEFT_TRIGGER_FFB: u8 = 0x08;
    pub const ALLOW_HEADPHONE_VOLUME: u8 = 0x10;
    pub const ALLOW_SPEAKER_VOLUME: u8 = 0x20;
    pub const ALLOW_MIC_VOLUME: u8 = 0x40;
    pub const ALLOW_AUDIO_CONTROL: u8 = 0x80;
}

/// Valid Flag 1 bits
#[allow(dead_code)]
mod valid_flag1 {
    pub const ALLOW_MUTE_LIGHT: u8 = 0x01;
    pub const ALLOW_AUDIO_MUTE: u8 = 0x02;
    pub const ALLOW_LED_COLOR: u8 = 0x04;
    pub const RESET_LIGHTS: u8 = 0x08;
    pub const ALLOW_PLAYER_INDICATORS: u8 = 0x10;
    pub const ALLOW_HAPTIC_LOW_PASS_FILTER: u8 = 0x20;
    pub const ALLOW_MOTOR_POWER_LEVEL: u8 = 0x40;
    pub const ALLOW_AUDIO_CONTROL_2: u8 = 0x80;
}

/// Errors that can occur when generating output reports
#[derive(Error, Debug, Clone, PartialEq)]
pub enum DualSenseOutputError {
    #[error("Invalid trigger position: {0} (must be 0-9)")]
    InvalidTriggerPosition(u8),
    #[error("Invalid trigger strength: {0} (must be 1-8)")]
    InvalidTriggerStrength(u8),
    #[error("Invalid effect parameters")]
    InvalidEffectParameters,
}

/// Adaptive trigger effect types
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "type")]
pub enum AdaptiveTriggerEffect {
    /// No effect (trigger feels normal)
    #[default]
    Off,

    /// Continuous resistance starting at a position
    /// - position: 0-9 (where resistance starts)
    /// - strength: 1-8 (how strong the resistance is)
    Feedback { position: u8, strength: u8 },

    /// Weapon/gun trigger feel - resistance with defined start/end
    /// - start: 2-7 (where resistance starts)
    /// - end: start+1 to 8 (where resistance ends)
    /// - strength: 1-8
    Weapon { start: u8, end: u8, strength: u8 },

    /// Bow-like effect - resistance with snap-back
    /// - start: 0-8
    /// - end: start+1 to 8
    /// - strength: 1-8 (pull resistance)
    /// - snap_force: 1-8 (snap-back force)
    Bow {
        start: u8,
        end: u8,
        strength: u8,
        snap_force: u8,
    },

    /// Vibration effect on the trigger
    /// - position: 0-9 (where vibration starts)
    /// - amplitude: 0-255
    /// - frequency: 0-255 Hz
    Vibration {
        position: u8,
        amplitude: u8,
        frequency: u8,
    },

    /// Galloping/rhythmic effect
    /// - start: 0-8
    /// - end: start+1 to 9
    /// - first_foot: 0-6
    /// - second_foot: first+1 to 7
    /// - frequency: Hz
    Galloping {
        start: u8,
        end: u8,
        first_foot: u8,
        second_foot: u8,
        frequency: u8,
    },

    /// Machine gun effect - alternating amplitudes
    /// - start: 0-8
    /// - end: start+1 to 9
    /// - strength_a: 1-8
    /// - strength_b: 1-8
    /// - frequency: Hz
    /// - period: tenths of a second
    Machine {
        start: u8,
        end: u8,
        strength_a: u8,
        strength_b: u8,
        frequency: u8,
        period: u8,
    },
}

impl AdaptiveTriggerEffect {
    /// Get the effect mode byte
    fn mode_byte(&self) -> u8 {
        match self {
            AdaptiveTriggerEffect::Off => 0x05,
            AdaptiveTriggerEffect::Feedback { .. } => 0x21,
            AdaptiveTriggerEffect::Bow { .. } => 0x22,
            AdaptiveTriggerEffect::Galloping { .. } => 0x23,
            AdaptiveTriggerEffect::Weapon { .. } => 0x25,
            AdaptiveTriggerEffect::Vibration { .. } => 0x26,
            AdaptiveTriggerEffect::Machine { .. } => 0x27,
        }
    }

    /// Encode the effect into 11 bytes
    fn encode(&self) -> Result<[u8; 11], DualSenseOutputError> {
        let mut bytes = [0u8; 11];
        bytes[0] = self.mode_byte();

        match self {
            AdaptiveTriggerEffect::Off => {
                // All zeros after mode byte
            }
            AdaptiveTriggerEffect::Feedback { position, strength } => {
                if *position > 9 {
                    return Err(DualSenseOutputError::InvalidTriggerPosition(*position));
                }
                if *strength == 0 || *strength > 8 {
                    return Err(DualSenseOutputError::InvalidTriggerStrength(*strength));
                }
                // Create zone bitmap for position to end (zones position-9 active)
                let zone_mask: u16 = 0x03FF >> *position; // All zones from position onwards
                bytes[1] = zone_mask as u8;
                bytes[2] = (zone_mask >> 8) as u8;
                // Force value: (strength-1) repeated for active zones
                let force_bits = (*strength - 1) as u32;
                // Pack force into bytes 3-6 (each zone gets 3 bits)
                let mut force_packed: u32 = 0;
                for i in 0..(10 - *position) {
                    force_packed |= force_bits << (i * 3);
                }
                bytes[3] = force_packed as u8;
                bytes[4] = (force_packed >> 8) as u8;
                bytes[5] = (force_packed >> 16) as u8;
                bytes[6] = (force_packed >> 24) as u8;
            }
            AdaptiveTriggerEffect::Weapon {
                start,
                end,
                strength,
            } => {
                if *start < 2 || *start > 7 {
                    return Err(DualSenseOutputError::InvalidTriggerPosition(*start));
                }
                if *end <= *start || *end > 8 {
                    return Err(DualSenseOutputError::InvalidTriggerPosition(*end));
                }
                if *strength == 0 || *strength > 8 {
                    return Err(DualSenseOutputError::InvalidTriggerStrength(*strength));
                }
                bytes[1] = *start;
                bytes[2] = *end;
                bytes[3] = *strength - 1; // strength-1 stored
            }
            AdaptiveTriggerEffect::Bow {
                start,
                end,
                strength,
                snap_force,
            } => {
                if *start > 8 {
                    return Err(DualSenseOutputError::InvalidTriggerPosition(*start));
                }
                if *end <= *start || *end > 8 {
                    return Err(DualSenseOutputError::InvalidTriggerPosition(*end));
                }
                if *strength == 0 || *strength > 8 {
                    return Err(DualSenseOutputError::InvalidTriggerStrength(*strength));
                }
                if *snap_force == 0 || *snap_force > 8 {
                    return Err(DualSenseOutputError::InvalidTriggerStrength(*snap_force));
                }
                bytes[1] = *start;
                bytes[2] = *end;
                bytes[3] = (*strength - 1) | ((*snap_force - 1) << 4);
            }
            AdaptiveTriggerEffect::Vibration {
                position,
                amplitude,
                frequency,
            } => {
                if *position > 9 {
                    return Err(DualSenseOutputError::InvalidTriggerPosition(*position));
                }
                // Zone bitmap from position onwards
                let zone_mask: u16 = 0x03FF >> *position;
                bytes[1] = zone_mask as u8;
                bytes[2] = (zone_mask >> 8) as u8;
                // Amplitude packed similar to force
                let amp_bits = (*amplitude as u32).min(7);
                let mut amp_packed: u32 = 0;
                for i in 0..(10 - *position) {
                    amp_packed |= amp_bits << (i * 3);
                }
                bytes[3] = amp_packed as u8;
                bytes[4] = (amp_packed >> 8) as u8;
                bytes[5] = (amp_packed >> 16) as u8;
                bytes[6] = (amp_packed >> 24) as u8;
                bytes[9] = *frequency;
            }
            AdaptiveTriggerEffect::Galloping {
                start,
                end,
                first_foot,
                second_foot,
                frequency,
            } => {
                if *start > 8 {
                    return Err(DualSenseOutputError::InvalidTriggerPosition(*start));
                }
                if *end <= *start || *end > 9 {
                    return Err(DualSenseOutputError::InvalidTriggerPosition(*end));
                }
                bytes[1] = *start;
                bytes[2] = *end;
                bytes[3] = (*first_foot & 0x07) | ((*second_foot & 0x07) << 3);
                bytes[4] = *frequency;
            }
            AdaptiveTriggerEffect::Machine {
                start,
                end,
                strength_a,
                strength_b,
                frequency,
                period,
            } => {
                if *start > 8 {
                    return Err(DualSenseOutputError::InvalidTriggerPosition(*start));
                }
                if *end <= *start || *end > 9 {
                    return Err(DualSenseOutputError::InvalidTriggerPosition(*end));
                }
                if *strength_a == 0 || *strength_a > 8 {
                    return Err(DualSenseOutputError::InvalidTriggerStrength(*strength_a));
                }
                if *strength_b == 0 || *strength_b > 8 {
                    return Err(DualSenseOutputError::InvalidTriggerStrength(*strength_b));
                }
                bytes[1] = *start;
                bytes[2] = *end;
                bytes[3] = (*strength_a - 1) | ((*strength_b - 1) << 4);
                bytes[4] = *frequency;
                bytes[5] = *period;
            }
        }

        Ok(bytes)
    }
}

/// Mute button LED mode
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MuteLedMode {
    #[default]
    Off,
    On,
    Breathing,
}

impl MuteLedMode {
    fn to_byte(self) -> u8 {
        match self {
            MuteLedMode::Off => 0x00,
            MuteLedMode::On => 0x01,
            MuteLedMode::Breathing => 0x02,
        }
    }
}

/// RGB lightbar color
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct LightbarColor {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

impl LightbarColor {
    pub fn new(red: u8, green: u8, blue: u8) -> Self {
        Self { red, green, blue }
    }

    /// Common colors
    pub fn off() -> Self {
        Self::new(0, 0, 0)
    }

    pub fn white() -> Self {
        Self::new(255, 255, 255)
    }

    pub fn red() -> Self {
        Self::new(255, 0, 0)
    }

    pub fn green() -> Self {
        Self::new(0, 255, 0)
    }

    pub fn blue() -> Self {
        Self::new(0, 0, 255)
    }

    pub fn cyan() -> Self {
        Self::new(0, 255, 255)
    }

    pub fn magenta() -> Self {
        Self::new(255, 0, 255)
    }

    pub fn yellow() -> Self {
        Self::new(255, 255, 0)
    }
}

/// Player indicator LEDs (5 white LEDs under touchpad)
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct PlayerLeds {
    /// Bitmask of which LEDs are on (bits 0-4)
    pub leds: u8,
    /// If true, LEDs change instantly; if false, fade in
    pub instant: bool,
}

impl PlayerLeds {
    /// Create from raw bitmask
    pub fn from_bitmask(leds: u8, instant: bool) -> Self {
        Self {
            leds: leds & 0x1F,
            instant,
        }
    }

    /// No LEDs on
    pub fn off() -> Self {
        Self {
            leds: 0,
            instant: true,
        }
    }

    /// All LEDs on
    pub fn all() -> Self {
        Self {
            leds: 0x1F,
            instant: true,
        }
    }

    /// Player 1 pattern (center LED)
    pub fn player1() -> Self {
        Self {
            leds: 0x04,
            instant: true,
        }
    }

    /// Player 2 pattern
    pub fn player2() -> Self {
        Self {
            leds: 0x0A,
            instant: true,
        }
    }

    /// Player 3 pattern
    pub fn player3() -> Self {
        Self {
            leds: 0x15,
            instant: true,
        }
    }

    /// Player 4 pattern
    pub fn player4() -> Self {
        Self {
            leds: 0x1B,
            instant: true,
        }
    }

    fn to_byte(self) -> u8 {
        self.leds | if self.instant { 0x20 } else { 0x00 }
    }
}

/// Complete DualSense output configuration
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DualSenseOutput {
    /// Right (light) rumble motor intensity (0-255)
    pub rumble_right: u8,
    /// Left (heavy) rumble motor intensity (0-255)
    pub rumble_left: u8,
    /// Right trigger (R2) adaptive effect
    pub right_trigger: AdaptiveTriggerEffect,
    /// Left trigger (L2) adaptive effect
    pub left_trigger: AdaptiveTriggerEffect,
    /// Mute button LED mode
    pub mute_led: MuteLedMode,
    /// Lightbar color
    pub lightbar: LightbarColor,
    /// Player indicator LEDs
    pub player_leds: PlayerLeds,
}

impl DualSenseOutput {
    /// Create a new output with all defaults (neutral state)
    pub fn new() -> Self {
        Self::default()
    }

    /// Set rumble intensity for both motors
    pub fn with_rumble(mut self, left: u8, right: u8) -> Self {
        self.rumble_left = left;
        self.rumble_right = right;
        self
    }

    /// Set right trigger effect
    pub fn with_right_trigger(mut self, effect: AdaptiveTriggerEffect) -> Self {
        self.right_trigger = effect;
        self
    }

    /// Set left trigger effect
    pub fn with_left_trigger(mut self, effect: AdaptiveTriggerEffect) -> Self {
        self.left_trigger = effect;
        self
    }

    /// Set both triggers to the same effect
    pub fn with_triggers(mut self, effect: AdaptiveTriggerEffect) -> Self {
        self.right_trigger = effect.clone();
        self.left_trigger = effect;
        self
    }

    /// Set lightbar color
    pub fn with_lightbar(mut self, color: LightbarColor) -> Self {
        self.lightbar = color;
        self
    }

    /// Set mute LED mode
    pub fn with_mute_led(mut self, mode: MuteLedMode) -> Self {
        self.mute_led = mode;
        self
    }

    /// Set player LEDs
    pub fn with_player_leds(mut self, leds: PlayerLeds) -> Self {
        self.player_leds = leds;
        self
    }

    /// Build the USB output report (48 bytes)
    pub fn build_usb_report(
        &self,
    ) -> Result<[u8; DUALSENSE_OUTPUT_REPORT_SIZE], DualSenseOutputError> {
        let mut report = [0u8; DUALSENSE_OUTPUT_REPORT_SIZE];

        // Report ID
        report[0] = DUALSENSE_OUTPUT_REPORT_ID;

        // Build valid flags based on what we're setting
        let mut valid_flag0: u8 = 0;
        let mut valid_flag1: u8 = 0;

        // Rumble
        if self.rumble_left > 0 || self.rumble_right > 0 {
            valid_flag0 |= valid_flag0::ENABLE_RUMBLE_EMULATION;
            valid_flag0 |= valid_flag0::USE_RUMBLE_NOT_HAPTICS;
        }

        // Triggers
        if !matches!(self.right_trigger, AdaptiveTriggerEffect::Off) {
            valid_flag0 |= valid_flag0::ALLOW_RIGHT_TRIGGER_FFB;
        }
        if !matches!(self.left_trigger, AdaptiveTriggerEffect::Off) {
            valid_flag0 |= valid_flag0::ALLOW_LEFT_TRIGGER_FFB;
        }

        // Mute LED
        valid_flag1 |= valid_flag1::ALLOW_MUTE_LIGHT;

        // Lightbar - always set ResetLights to take control from firmware
        valid_flag1 |= valid_flag1::ALLOW_LED_COLOR;
        valid_flag1 |= valid_flag1::RESET_LIGHTS;

        // Player LEDs
        valid_flag1 |= valid_flag1::ALLOW_PLAYER_INDICATORS;

        report[1] = valid_flag0;
        report[2] = valid_flag1;

        // Rumble motors
        report[3] = self.rumble_right;
        report[4] = self.rumble_left;

        // Mute LED
        report[9] = self.mute_led.to_byte();

        // Right trigger effect (bytes 11-21)
        let right_effect = self.right_trigger.encode()?;
        report[11..22].copy_from_slice(&right_effect);

        // Left trigger effect (bytes 22-32)
        let left_effect = self.left_trigger.encode()?;
        report[22..33].copy_from_slice(&left_effect);

        // Player LEDs
        report[44] = self.player_leds.to_byte();

        // Lightbar RGB
        report[45] = self.lightbar.red;
        report[46] = self.lightbar.green;
        report[47] = self.lightbar.blue;

        Ok(report)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ========== AdaptiveTriggerEffect Tests ==========

    #[test]
    fn test_trigger_effect_off_mode_byte() {
        assert_eq!(AdaptiveTriggerEffect::Off.mode_byte(), 0x05);
    }

    #[test]
    fn test_trigger_effect_feedback_mode_byte() {
        let effect = AdaptiveTriggerEffect::Feedback {
            position: 0,
            strength: 1,
        };
        assert_eq!(effect.mode_byte(), 0x21);
    }

    #[test]
    fn test_trigger_effect_weapon_mode_byte() {
        let effect = AdaptiveTriggerEffect::Weapon {
            start: 2,
            end: 5,
            strength: 4,
        };
        assert_eq!(effect.mode_byte(), 0x25);
    }

    #[test]
    fn test_trigger_effect_bow_mode_byte() {
        let effect = AdaptiveTriggerEffect::Bow {
            start: 0,
            end: 4,
            strength: 4,
            snap_force: 2,
        };
        assert_eq!(effect.mode_byte(), 0x22);
    }

    #[test]
    fn test_trigger_effect_vibration_mode_byte() {
        let effect = AdaptiveTriggerEffect::Vibration {
            position: 0,
            amplitude: 128,
            frequency: 60,
        };
        assert_eq!(effect.mode_byte(), 0x26);
    }

    #[test]
    fn test_trigger_effect_galloping_mode_byte() {
        let effect = AdaptiveTriggerEffect::Galloping {
            start: 0,
            end: 5,
            first_foot: 1,
            second_foot: 3,
            frequency: 30,
        };
        assert_eq!(effect.mode_byte(), 0x23);
    }

    #[test]
    fn test_trigger_effect_machine_mode_byte() {
        let effect = AdaptiveTriggerEffect::Machine {
            start: 0,
            end: 5,
            strength_a: 4,
            strength_b: 2,
            frequency: 40,
            period: 5,
        };
        assert_eq!(effect.mode_byte(), 0x27);
    }

    #[test]
    fn test_trigger_effect_off_encode() {
        let effect = AdaptiveTriggerEffect::Off;
        let encoded = effect.encode().unwrap();
        assert_eq!(encoded[0], 0x05); // Mode byte
        assert!(encoded[1..].iter().all(|&b| b == 0)); // Rest should be zeros
    }

    #[test]
    fn test_trigger_effect_feedback_encode() {
        let effect = AdaptiveTriggerEffect::Feedback {
            position: 3,
            strength: 5,
        };
        let encoded = effect.encode().unwrap();
        assert_eq!(encoded[0], 0x21); // Mode byte
                                      // Zone mask should have bits for zones 3-9
    }

    #[test]
    fn test_trigger_effect_feedback_invalid_position() {
        let effect = AdaptiveTriggerEffect::Feedback {
            position: 10, // Invalid
            strength: 5,
        };
        assert!(matches!(
            effect.encode(),
            Err(DualSenseOutputError::InvalidTriggerPosition(10))
        ));
    }

    #[test]
    fn test_trigger_effect_feedback_invalid_strength_zero() {
        let effect = AdaptiveTriggerEffect::Feedback {
            position: 3,
            strength: 0, // Invalid
        };
        assert!(matches!(
            effect.encode(),
            Err(DualSenseOutputError::InvalidTriggerStrength(0))
        ));
    }

    #[test]
    fn test_trigger_effect_feedback_invalid_strength_high() {
        let effect = AdaptiveTriggerEffect::Feedback {
            position: 3,
            strength: 9, // Invalid
        };
        assert!(matches!(
            effect.encode(),
            Err(DualSenseOutputError::InvalidTriggerStrength(9))
        ));
    }

    #[test]
    fn test_trigger_effect_weapon_encode() {
        let effect = AdaptiveTriggerEffect::Weapon {
            start: 2,
            end: 5,
            strength: 8,
        };
        let encoded = effect.encode().unwrap();
        assert_eq!(encoded[0], 0x25);
        assert_eq!(encoded[1], 2); // Start
        assert_eq!(encoded[2], 5); // End
        assert_eq!(encoded[3], 7); // strength-1
    }

    #[test]
    fn test_trigger_effect_weapon_invalid_start() {
        let effect = AdaptiveTriggerEffect::Weapon {
            start: 1, // Must be 2-7
            end: 5,
            strength: 4,
        };
        assert!(effect.encode().is_err());
    }

    #[test]
    fn test_trigger_effect_weapon_invalid_end() {
        let effect = AdaptiveTriggerEffect::Weapon {
            start: 5,
            end: 5, // Must be > start
            strength: 4,
        };
        assert!(effect.encode().is_err());
    }

    #[test]
    fn test_trigger_effect_bow_encode() {
        let effect = AdaptiveTriggerEffect::Bow {
            start: 1,
            end: 6,
            strength: 4,
            snap_force: 3,
        };
        let encoded = effect.encode().unwrap();
        assert_eq!(encoded[0], 0x22);
        assert_eq!(encoded[1], 1);
        assert_eq!(encoded[2], 6);
        assert_eq!(encoded[3], 3 | (2 << 4)); // (strength-1) | ((snap_force-1) << 4)
    }

    #[test]
    fn test_trigger_effect_vibration_encode() {
        let effect = AdaptiveTriggerEffect::Vibration {
            position: 2,
            amplitude: 200,
            frequency: 120,
        };
        let encoded = effect.encode().unwrap();
        assert_eq!(encoded[0], 0x26);
        assert_eq!(encoded[9], 120); // Frequency
    }

    #[test]
    fn test_trigger_effect_galloping_encode() {
        let effect = AdaptiveTriggerEffect::Galloping {
            start: 0,
            end: 5,
            first_foot: 2,
            second_foot: 4,
            frequency: 50,
        };
        let encoded = effect.encode().unwrap();
        assert_eq!(encoded[0], 0x23);
        assert_eq!(encoded[1], 0);
        assert_eq!(encoded[2], 5);
        assert_eq!(encoded[3], 2 | (4 << 3)); // first_foot | (second_foot << 3)
        assert_eq!(encoded[4], 50);
    }

    #[test]
    fn test_trigger_effect_machine_encode() {
        let effect = AdaptiveTriggerEffect::Machine {
            start: 1,
            end: 7,
            strength_a: 6,
            strength_b: 3,
            frequency: 80,
            period: 10,
        };
        let encoded = effect.encode().unwrap();
        assert_eq!(encoded[0], 0x27);
        assert_eq!(encoded[1], 1);
        assert_eq!(encoded[2], 7);
        assert_eq!(encoded[3], 5 | (2 << 4)); // (strength_a-1) | ((strength_b-1) << 4)
        assert_eq!(encoded[4], 80);
        assert_eq!(encoded[5], 10);
    }

    // ========== MuteLedMode Tests ==========

    #[test]
    fn test_mute_led_off() {
        assert_eq!(MuteLedMode::Off.to_byte(), 0x00);
    }

    #[test]
    fn test_mute_led_on() {
        assert_eq!(MuteLedMode::On.to_byte(), 0x01);
    }

    #[test]
    fn test_mute_led_breathing() {
        assert_eq!(MuteLedMode::Breathing.to_byte(), 0x02);
    }

    // ========== LightbarColor Tests ==========

    #[test]
    fn test_lightbar_color_new() {
        let color = LightbarColor::new(100, 150, 200);
        assert_eq!(color.red, 100);
        assert_eq!(color.green, 150);
        assert_eq!(color.blue, 200);
    }

    #[test]
    fn test_lightbar_color_presets() {
        assert_eq!(LightbarColor::off(), LightbarColor::new(0, 0, 0));
        assert_eq!(LightbarColor::white(), LightbarColor::new(255, 255, 255));
        assert_eq!(LightbarColor::red(), LightbarColor::new(255, 0, 0));
        assert_eq!(LightbarColor::green(), LightbarColor::new(0, 255, 0));
        assert_eq!(LightbarColor::blue(), LightbarColor::new(0, 0, 255));
        assert_eq!(LightbarColor::cyan(), LightbarColor::new(0, 255, 255));
        assert_eq!(LightbarColor::magenta(), LightbarColor::new(255, 0, 255));
        assert_eq!(LightbarColor::yellow(), LightbarColor::new(255, 255, 0));
    }

    // ========== PlayerLeds Tests ==========

    #[test]
    fn test_player_leds_off() {
        let leds = PlayerLeds::off();
        assert_eq!(leds.leds, 0);
        assert!(leds.instant);
    }

    #[test]
    fn test_player_leds_all() {
        let leds = PlayerLeds::all();
        assert_eq!(leds.leds, 0x1F);
    }

    #[test]
    fn test_player_leds_player_patterns() {
        assert_eq!(PlayerLeds::player1().leds, 0x04);
        assert_eq!(PlayerLeds::player2().leds, 0x0A);
        assert_eq!(PlayerLeds::player3().leds, 0x15);
        assert_eq!(PlayerLeds::player4().leds, 0x1B);
    }

    #[test]
    fn test_player_leds_to_byte_instant() {
        let leds = PlayerLeds {
            leds: 0x0A,
            instant: true,
        };
        assert_eq!(leds.to_byte(), 0x2A); // 0x0A | 0x20
    }

    #[test]
    fn test_player_leds_to_byte_fade() {
        let leds = PlayerLeds {
            leds: 0x0A,
            instant: false,
        };
        assert_eq!(leds.to_byte(), 0x0A); // No 0x20 flag
    }

    #[test]
    fn test_player_leds_from_bitmask_clamps() {
        let leds = PlayerLeds::from_bitmask(0xFF, true);
        assert_eq!(leds.leds, 0x1F); // Should be clamped to 5 bits
    }

    // ========== DualSenseOutput Tests ==========

    #[test]
    fn test_dualsense_output_default() {
        let output = DualSenseOutput::default();
        assert_eq!(output.rumble_left, 0);
        assert_eq!(output.rumble_right, 0);
        assert_eq!(output.right_trigger, AdaptiveTriggerEffect::Off);
        assert_eq!(output.left_trigger, AdaptiveTriggerEffect::Off);
        assert_eq!(output.mute_led, MuteLedMode::Off);
        assert_eq!(output.lightbar, LightbarColor::default());
        assert_eq!(output.player_leds, PlayerLeds::default());
    }

    #[test]
    fn test_dualsense_output_builder() {
        let output = DualSenseOutput::new()
            .with_rumble(128, 64)
            .with_lightbar(LightbarColor::blue())
            .with_mute_led(MuteLedMode::On)
            .with_player_leds(PlayerLeds::player1());

        assert_eq!(output.rumble_left, 128);
        assert_eq!(output.rumble_right, 64);
        assert_eq!(output.lightbar, LightbarColor::blue());
        assert_eq!(output.mute_led, MuteLedMode::On);
        assert_eq!(output.player_leds, PlayerLeds::player1());
    }

    #[test]
    fn test_dualsense_output_with_triggers() {
        let effect = AdaptiveTriggerEffect::Feedback {
            position: 2,
            strength: 5,
        };
        let output = DualSenseOutput::new().with_triggers(effect.clone());

        assert_eq!(output.right_trigger, effect);
        assert_eq!(output.left_trigger, effect);
    }

    #[test]
    fn test_build_usb_report_structure() {
        let output = DualSenseOutput::new()
            .with_rumble(100, 50)
            .with_lightbar(LightbarColor::new(10, 20, 30))
            .with_player_leds(PlayerLeds::player2());

        let report = output.build_usb_report().unwrap();

        // Report ID
        assert_eq!(report[0], 0x02);

        // Rumble motors
        assert_eq!(report[3], 50); // Right motor
        assert_eq!(report[4], 100); // Left motor

        // Lightbar RGB
        assert_eq!(report[45], 10); // Red
        assert_eq!(report[46], 20); // Green
        assert_eq!(report[47], 30); // Blue

        // Player LEDs
        assert_eq!(report[44], PlayerLeds::player2().to_byte());
    }

    #[test]
    fn test_build_usb_report_size() {
        let output = DualSenseOutput::new();
        let report = output.build_usb_report().unwrap();
        assert_eq!(report.len(), DUALSENSE_OUTPUT_REPORT_SIZE);
    }

    #[test]
    fn test_build_usb_report_valid_flags_with_rumble() {
        let output = DualSenseOutput::new().with_rumble(100, 50);
        let report = output.build_usb_report().unwrap();

        // Valid Flag 0 should have rumble bits set
        assert!(report[1] & valid_flag0::ENABLE_RUMBLE_EMULATION != 0);
        assert!(report[1] & valid_flag0::USE_RUMBLE_NOT_HAPTICS != 0);
    }

    #[test]
    fn test_build_usb_report_valid_flags_with_triggers() {
        let output = DualSenseOutput::new()
            .with_right_trigger(AdaptiveTriggerEffect::Feedback {
                position: 2,
                strength: 4,
            })
            .with_left_trigger(AdaptiveTriggerEffect::Weapon {
                start: 2,
                end: 5,
                strength: 6,
            });
        let report = output.build_usb_report().unwrap();

        // Valid Flag 0 should have trigger bits set
        assert!(report[1] & valid_flag0::ALLOW_RIGHT_TRIGGER_FFB != 0);
        assert!(report[1] & valid_flag0::ALLOW_LEFT_TRIGGER_FFB != 0);
    }

    #[test]
    fn test_build_usb_report_valid_flags_led() {
        let output = DualSenseOutput::new();
        let report = output.build_usb_report().unwrap();

        // Valid Flag 1 should have LED bits set (we always set them)
        assert!(report[2] & valid_flag1::ALLOW_LED_COLOR != 0);
        assert!(report[2] & valid_flag1::RESET_LIGHTS != 0);
        assert!(report[2] & valid_flag1::ALLOW_PLAYER_INDICATORS != 0);
        assert!(report[2] & valid_flag1::ALLOW_MUTE_LIGHT != 0);
    }

    #[test]
    fn test_build_usb_report_mute_led() {
        let output = DualSenseOutput::new().with_mute_led(MuteLedMode::Breathing);
        let report = output.build_usb_report().unwrap();
        assert_eq!(report[9], 0x02);
    }

    #[test]
    fn test_build_usb_report_trigger_effects() {
        let output = DualSenseOutput::new().with_right_trigger(AdaptiveTriggerEffect::Weapon {
            start: 2,
            end: 5,
            strength: 8,
        });
        let report = output.build_usb_report().unwrap();

        // Right trigger effect starts at byte 11
        assert_eq!(report[11], 0x25); // Weapon mode
        assert_eq!(report[12], 2); // Start
        assert_eq!(report[13], 5); // End
        assert_eq!(report[14], 7); // strength-1
    }

    #[test]
    fn test_build_usb_report_with_invalid_effect_fails() {
        let output = DualSenseOutput::new().with_right_trigger(AdaptiveTriggerEffect::Feedback {
            position: 15, // Invalid
            strength: 4,
        });

        assert!(output.build_usb_report().is_err());
    }
}
