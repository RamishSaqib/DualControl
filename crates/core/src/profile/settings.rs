//! Profile settings and configuration

use serde::{Deserialize, Serialize};
use std::path::Path;
use thiserror::Error;

use super::mapping::{ButtonMapping, StickMapping};
use crate::output::{AdaptiveTriggerEffect, LightbarColor, MuteLedMode, PlayerLeds};

/// Errors that can occur with profiles
#[derive(Error, Debug)]
pub enum ProfileError {
    #[error("Failed to read profile: {0}")]
    ReadFailed(#[from] std::io::Error),
    #[error("Failed to parse profile: {0}")]
    ParseFailed(#[from] serde_json::Error),
    #[error("Profile not found: {0}")]
    NotFound(String),
    #[error("Invalid profile: {0}")]
    Invalid(String),
}

/// Response curve for analog sticks
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum StickCurve {
    /// Linear response (1:1)
    #[default]
    Linear,
    /// More precision at low values
    Enhanced,
    /// Even more precision at low values
    Aggressive,
    /// Faster response at low values
    Instant,
    /// Custom exponential curve
    Custom { exponent: f32 },
}

impl StickCurve {
    /// Apply the curve to a normalized value (-1.0 to 1.0)
    pub fn apply(&self, value: f32) -> f32 {
        let sign = value.signum();
        let abs_value = value.abs();

        let curved = match self {
            StickCurve::Linear => abs_value,
            StickCurve::Enhanced => abs_value.powf(1.5),
            StickCurve::Aggressive => abs_value.powf(2.0),
            StickCurve::Instant => abs_value.powf(0.7),
            StickCurve::Custom { exponent } => abs_value.powf(*exponent),
        };

        sign * curved.min(1.0)
    }
}

/// Shape of the deadzone
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum DeadzoneShape {
    /// Circular deadzone (most common)
    #[default]
    Circle,
    /// Square deadzone
    Square,
    /// Cross/plus shaped deadzone (separate X and Y)
    Cross,
}

/// Stick configuration settings
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StickSettings {
    /// Inner deadzone (0.0 to 1.0, typically 0.05-0.15)
    pub deadzone: f32,
    /// Outer limit / anti-deadzone (0.0 to 1.0, typically 0.95-1.0)
    pub anti_deadzone: f32,
    /// Shape of the deadzone
    pub deadzone_shape: DeadzoneShape,
    /// Response curve
    pub curve: StickCurve,
    /// Sensitivity multiplier (1.0 = normal)
    pub sensitivity: f32,
}

impl Default for StickSettings {
    fn default() -> Self {
        Self {
            deadzone: 0.1,
            anti_deadzone: 1.0,
            deadzone_shape: DeadzoneShape::Circle,
            curve: StickCurve::Linear,
            sensitivity: 1.0,
        }
    }
}

impl StickSettings {
    /// Apply settings to a stick axis value
    /// Input: -128 to 127
    /// Output: -128 to 127 after deadzone, curve, and sensitivity
    pub fn apply(&self, x: i8, y: i8) -> (i8, i8) {
        // Normalize to -1.0 to 1.0
        // Use 128.0 for negative values to handle -128 correctly
        let nx = if x >= 0 {
            x as f32 / 127.0
        } else {
            x as f32 / 128.0
        };
        let ny = if y >= 0 {
            y as f32 / 127.0
        } else {
            y as f32 / 128.0
        };

        // Calculate magnitude
        let magnitude = match self.deadzone_shape {
            DeadzoneShape::Circle => (nx * nx + ny * ny).sqrt(),
            DeadzoneShape::Square => nx.abs().max(ny.abs()),
            DeadzoneShape::Cross => {
                // Apply deadzone separately to each axis
                let dx = if nx.abs() < self.deadzone { 0.0 } else { nx };
                let dy = if ny.abs() < self.deadzone { 0.0 } else { ny };
                // For cross deadzone, process each axis independently below
                // Just use a dummy magnitude here
                (dx * dx + dy * dy).sqrt()
            }
        };

        // Check if within deadzone (for Circle and Square shapes)
        if matches!(
            self.deadzone_shape,
            DeadzoneShape::Circle | DeadzoneShape::Square
        ) && magnitude < self.deadzone
        {
            return (0, 0);
        }

        // For Cross shape, apply deadzone per-axis
        let (processed_x, processed_y) = if self.deadzone_shape == DeadzoneShape::Cross {
            let ax = if nx.abs() < self.deadzone {
                0.0
            } else {
                // Rescale from deadzone to 1.0
                let rescaled = (nx.abs() - self.deadzone) / (1.0 - self.deadzone);
                nx.signum() * rescaled.min(1.0)
            };
            let ay = if ny.abs() < self.deadzone {
                0.0
            } else {
                let rescaled = (ny.abs() - self.deadzone) / (1.0 - self.deadzone);
                ny.signum() * rescaled.min(1.0)
            };
            (ax, ay)
        } else {
            // Rescale from deadzone to anti-deadzone
            let rescaled_mag = (magnitude - self.deadzone) / (self.anti_deadzone - self.deadzone);
            let rescaled_mag = rescaled_mag.clamp(0.0, 1.0);

            // Normalize direction
            let dir_x = if magnitude > 0.0 { nx / magnitude } else { 0.0 };
            let dir_y = if magnitude > 0.0 { ny / magnitude } else { 0.0 };

            (dir_x * rescaled_mag, dir_y * rescaled_mag)
        };

        // Apply curve
        let curved_x = self.curve.apply(processed_x);
        let curved_y = self.curve.apply(processed_y);

        // Apply sensitivity
        let final_x = (curved_x * self.sensitivity).clamp(-1.0, 1.0);
        let final_y = (curved_y * self.sensitivity).clamp(-1.0, 1.0);

        // Convert back to i8
        let out_x = (final_x * 127.0).round() as i8;
        let out_y = (final_y * 127.0).round() as i8;

        (out_x, out_y)
    }
}

/// Trigger configuration settings
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TriggerSettings {
    /// Minimum value before trigger activates (0-255)
    pub deadzone: u8,
    /// Maximum value (0-255, useful for hair triggers)
    pub max_output: u8,
    /// Sensitivity multiplier
    pub sensitivity: f32,
    /// Use as button (full press at threshold)
    pub hair_trigger: bool,
    /// Threshold for hair trigger mode (0-255)
    pub hair_trigger_threshold: u8,
}

impl Default for TriggerSettings {
    fn default() -> Self {
        Self {
            deadzone: 0,
            max_output: 255,
            sensitivity: 1.0,
            hair_trigger: false,
            hair_trigger_threshold: 128,
        }
    }
}

impl TriggerSettings {
    /// Apply settings to a trigger value
    /// Input: 0-255
    /// Output: 0-255 after deadzone and sensitivity
    pub fn apply(&self, value: u8) -> u8 {
        // Check deadzone (values at or below deadzone are treated as zero)
        if value <= self.deadzone {
            return 0;
        }

        // Hair trigger mode
        if self.hair_trigger && value >= self.hair_trigger_threshold {
            return self.max_output;
        }

        // Rescale from deadzone to max
        let range = self.max_output.saturating_sub(self.deadzone);
        if range == 0 {
            return if value > self.deadzone {
                self.max_output
            } else {
                0
            };
        }

        let normalized = (value - self.deadzone) as f32 / range as f32;
        let scaled = (normalized * self.sensitivity).clamp(0.0, 1.0);

        (scaled * self.max_output as f32).round() as u8
    }
}

/// LED configuration for a profile
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LedSettings {
    /// Lightbar color
    pub lightbar: LightbarColor,
    /// Player LEDs pattern
    pub player_leds: PlayerLeds,
    /// Mute button LED mode
    pub mute_led: MuteLedMode,
    /// Pulse lightbar when low battery
    pub low_battery_pulse: bool,
}

impl Default for LedSettings {
    fn default() -> Self {
        Self {
            lightbar: LightbarColor::blue(),
            player_leds: PlayerLeds::off(),
            mute_led: MuteLedMode::Off,
            low_battery_pulse: true,
        }
    }
}

/// Adaptive trigger preset
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AdaptiveTriggerSettings {
    /// Effect for right trigger (R2)
    pub right_trigger: AdaptiveTriggerEffect,
    /// Effect for left trigger (L2)
    pub left_trigger: AdaptiveTriggerEffect,
}

impl Default for AdaptiveTriggerSettings {
    fn default() -> Self {
        Self {
            right_trigger: AdaptiveTriggerEffect::Off,
            left_trigger: AdaptiveTriggerEffect::Off,
        }
    }
}

/// A complete controller profile
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Profile {
    /// Profile name
    pub name: String,
    /// Profile description
    #[serde(default)]
    pub description: String,
    /// Button mappings
    #[serde(default)]
    pub buttons: ButtonMapping,
    /// Stick mappings (inversions, swaps)
    #[serde(default)]
    pub stick_mapping: StickMapping,
    /// Left stick settings
    #[serde(default)]
    pub left_stick: StickSettings,
    /// Right stick settings
    #[serde(default)]
    pub right_stick: StickSettings,
    /// Left trigger settings
    #[serde(default)]
    pub left_trigger: TriggerSettings,
    /// Right trigger settings
    #[serde(default)]
    pub right_trigger: TriggerSettings,
    /// LED settings
    #[serde(default)]
    pub leds: LedSettings,
    /// Adaptive trigger settings
    #[serde(default)]
    pub adaptive_triggers: AdaptiveTriggerSettings,
    /// Associated application executable (for auto-switching)
    #[serde(default)]
    pub associated_apps: Vec<String>,
}

impl Default for Profile {
    fn default() -> Self {
        Self {
            name: "Default".to_string(),
            description: "Default controller profile".to_string(),
            buttons: ButtonMapping::default(),
            stick_mapping: StickMapping::default(),
            left_stick: StickSettings::default(),
            right_stick: StickSettings::default(),
            left_trigger: TriggerSettings::default(),
            right_trigger: TriggerSettings::default(),
            leds: LedSettings::default(),
            adaptive_triggers: AdaptiveTriggerSettings::default(),
            associated_apps: Vec::new(),
        }
    }
}

impl Profile {
    /// Create a new profile with the given name
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            ..Default::default()
        }
    }

    /// Load a profile from a JSON file
    pub fn load(path: impl AsRef<Path>) -> Result<Self, ProfileError> {
        let content = std::fs::read_to_string(path)?;
        let profile = serde_json::from_str(&content)?;
        Ok(profile)
    }

    /// Save the profile to a JSON file
    pub fn save(&self, path: impl AsRef<Path>) -> Result<(), ProfileError> {
        let content = serde_json::to_string_pretty(self)?;
        std::fs::write(path, content)?;
        Ok(())
    }

    /// Create a profile from JSON string
    pub fn from_json(json: &str) -> Result<Self, ProfileError> {
        let profile = serde_json::from_str(json)?;
        Ok(profile)
    }

    /// Serialize profile to JSON string
    pub fn to_json(&self) -> Result<String, ProfileError> {
        let json = serde_json::to_string_pretty(self)?;
        Ok(json)
    }

    /// Create a preset profile for FPS games
    pub fn fps_preset() -> Self {
        Self {
            name: "FPS".to_string(),
            description: "Optimized for first-person shooters".to_string(),
            left_stick: StickSettings {
                deadzone: 0.05,
                curve: StickCurve::Linear,
                sensitivity: 1.0,
                ..Default::default()
            },
            right_stick: StickSettings {
                deadzone: 0.05,
                curve: StickCurve::Enhanced,
                sensitivity: 1.2,
                ..Default::default()
            },
            right_trigger: TriggerSettings {
                hair_trigger: true,
                hair_trigger_threshold: 100,
                ..Default::default()
            },
            adaptive_triggers: AdaptiveTriggerSettings {
                right_trigger: AdaptiveTriggerEffect::Weapon {
                    start: 2,
                    end: 5,
                    strength: 6,
                },
                left_trigger: AdaptiveTriggerEffect::Feedback {
                    position: 3,
                    strength: 4,
                },
            },
            leds: LedSettings {
                lightbar: LightbarColor::red(),
                ..Default::default()
            },
            ..Default::default()
        }
    }

    /// Create a preset profile for racing games
    pub fn racing_preset() -> Self {
        Self {
            name: "Racing".to_string(),
            description: "Optimized for racing games".to_string(),
            left_stick: StickSettings {
                deadzone: 0.08,
                curve: StickCurve::Linear,
                sensitivity: 1.0,
                ..Default::default()
            },
            adaptive_triggers: AdaptiveTriggerSettings {
                right_trigger: AdaptiveTriggerEffect::Vibration {
                    position: 0,
                    amplitude: 128,
                    frequency: 30,
                },
                left_trigger: AdaptiveTriggerEffect::Feedback {
                    position: 2,
                    strength: 5,
                },
            },
            leds: LedSettings {
                lightbar: LightbarColor::green(),
                ..Default::default()
            },
            ..Default::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ========== StickCurve Tests ==========

    #[test]
    fn test_stick_curve_linear() {
        let curve = StickCurve::Linear;
        assert!((curve.apply(0.5) - 0.5).abs() < 0.001);
        assert!((curve.apply(-0.5) - (-0.5)).abs() < 0.001);
        assert!((curve.apply(1.0) - 1.0).abs() < 0.001);
    }

    #[test]
    fn test_stick_curve_enhanced() {
        let curve = StickCurve::Enhanced;
        // Enhanced should reduce low values
        let result = curve.apply(0.5);
        assert!(result < 0.5); // Should be less than linear
        assert!(result > 0.0);
    }

    #[test]
    fn test_stick_curve_aggressive() {
        let curve = StickCurve::Aggressive;
        let result = curve.apply(0.5);
        assert!((result - 0.25).abs() < 0.001); // 0.5^2 = 0.25
    }

    #[test]
    fn test_stick_curve_instant() {
        let curve = StickCurve::Instant;
        // Instant should boost low values
        let result = curve.apply(0.5);
        assert!(result > 0.5);
    }

    #[test]
    fn test_stick_curve_custom() {
        let curve = StickCurve::Custom { exponent: 2.0 };
        let result = curve.apply(0.5);
        assert!((result - 0.25).abs() < 0.001);
    }

    #[test]
    fn test_stick_curve_preserves_sign() {
        let curve = StickCurve::Enhanced;
        assert!(curve.apply(-0.5) < 0.0);
        assert!(curve.apply(0.5) > 0.0);
    }

    // ========== StickSettings Tests ==========

    #[test]
    fn test_stick_settings_default() {
        let settings = StickSettings::default();
        assert!((settings.deadzone - 0.1).abs() < 0.001);
        assert!((settings.anti_deadzone - 1.0).abs() < 0.001);
        assert!((settings.sensitivity - 1.0).abs() < 0.001);
    }

    #[test]
    fn test_stick_settings_apply_center() {
        let settings = StickSettings::default();
        let (x, y) = settings.apply(0, 0);
        assert_eq!((x, y), (0, 0));
    }

    #[test]
    fn test_stick_settings_apply_within_deadzone() {
        let settings = StickSettings {
            deadzone: 0.2,
            ..Default::default()
        };
        // 10 / 127 ≈ 0.08, which is less than 0.2 deadzone
        let (x, y) = settings.apply(10, 10);
        assert_eq!((x, y), (0, 0));
    }

    #[test]
    fn test_stick_settings_apply_full_value() {
        let settings = StickSettings::default();
        let (x, _y) = settings.apply(127, 0);
        // Should be close to max after rescaling
        assert!(x > 100);
    }

    // ========== TriggerSettings Tests ==========

    #[test]
    fn test_trigger_settings_default() {
        let settings = TriggerSettings::default();
        assert_eq!(settings.deadzone, 0);
        assert_eq!(settings.max_output, 255);
    }

    #[test]
    fn test_trigger_settings_apply_zero() {
        let settings = TriggerSettings::default();
        assert_eq!(settings.apply(0), 0);
    }

    #[test]
    fn test_trigger_settings_apply_max() {
        let settings = TriggerSettings::default();
        assert_eq!(settings.apply(255), 255);
    }

    #[test]
    fn test_trigger_settings_apply_with_deadzone() {
        let settings = TriggerSettings {
            deadzone: 50,
            ..Default::default()
        };
        assert_eq!(settings.apply(40), 0); // Below deadzone
        assert!(settings.apply(100) > 0); // Above deadzone
    }

    #[test]
    fn test_trigger_settings_hair_trigger() {
        let settings = TriggerSettings {
            hair_trigger: true,
            hair_trigger_threshold: 100,
            max_output: 255,
            ..Default::default()
        };
        assert_eq!(settings.apply(50), 50); // Below threshold
        assert_eq!(settings.apply(100), 255); // At threshold
        assert_eq!(settings.apply(150), 255); // Above threshold
    }

    // ========== Profile Tests ==========

    #[test]
    fn test_profile_default() {
        let profile = Profile::default();
        assert_eq!(profile.name, "Default");
    }

    #[test]
    fn test_profile_new() {
        let profile = Profile::new("Custom");
        assert_eq!(profile.name, "Custom");
    }

    #[test]
    fn test_profile_roundtrip_json() {
        let profile = Profile::default();
        let json = profile.to_json().unwrap();
        let restored = Profile::from_json(&json).unwrap();
        assert_eq!(profile, restored);
    }

    #[test]
    fn test_profile_fps_preset() {
        let profile = Profile::fps_preset();
        assert_eq!(profile.name, "FPS");
        assert!(profile.right_trigger.hair_trigger);
    }

    #[test]
    fn test_profile_racing_preset() {
        let profile = Profile::racing_preset();
        assert_eq!(profile.name, "Racing");
    }

    #[test]
    fn test_profile_json_format() {
        let profile = Profile::new("Test");
        let json = profile.to_json().unwrap();
        assert!(json.contains("\"name\": \"Test\""));
    }

    // ========== LedSettings Tests ==========

    #[test]
    fn test_led_settings_default() {
        let settings = LedSettings::default();
        assert_eq!(settings.lightbar, LightbarColor::blue());
        assert!(settings.low_battery_pulse);
    }

    // ========== AdaptiveTriggerSettings Tests ==========

    #[test]
    fn test_adaptive_trigger_settings_default() {
        let settings = AdaptiveTriggerSettings::default();
        assert_eq!(settings.right_trigger, AdaptiveTriggerEffect::Off);
        assert_eq!(settings.left_trigger, AdaptiveTriggerEffect::Off);
    }
}
