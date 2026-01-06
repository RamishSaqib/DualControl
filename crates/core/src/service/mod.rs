//! Controller service - ties together input, processing, and output
//!
//! The ControllerService is the main runtime component that:
//! - Polls connected controllers for input
//! - Applies profile settings (deadzones, curves, mappings)
//! - Sends output to virtual Xbox controllers via ViGEmBus
//! - Manages LED and haptic output to physical controllers

use std::time::Duration;
use thiserror::Error;

use crate::hid::{ConnectionType, ControllerInfo, ControllerType};
use crate::profile::{Profile, StickSettings, TriggerSettings};
use crate::protocol::ControllerState;

/// Errors that can occur in the controller service
#[derive(Error, Debug)]
pub enum ServiceError {
    #[error("No controller connected")]
    NoController,
    #[error("Controller disconnected")]
    Disconnected,
    #[error("Failed to read input: {0}")]
    InputError(String),
    #[error("Failed to send output: {0}")]
    OutputError(String),
    #[error("ViGEmBus not available")]
    VigemUnavailable,
}

/// Controller service configuration
#[derive(Debug, Clone)]
pub struct ServiceConfig {
    /// Polling rate in Hz (default: 250)
    pub poll_rate: u32,
    /// Enable Xbox controller emulation
    pub xbox_emulation: bool,
    /// Auto-reconnect on disconnect
    pub auto_reconnect: bool,
}

impl Default for ServiceConfig {
    fn default() -> Self {
        Self {
            poll_rate: 250, // 4ms per poll
            xbox_emulation: true,
            auto_reconnect: true,
        }
    }
}

impl ServiceConfig {
    /// Get the poll interval as a Duration
    pub fn poll_interval(&self) -> Duration {
        Duration::from_micros(1_000_000 / self.poll_rate as u64)
    }
}

/// Processed controller state after applying profile settings
#[derive(Debug, Clone, Default)]
pub struct ProcessedState {
    /// The raw input state
    pub raw: ControllerState,
    /// Left stick after deadzone/curve/sensitivity
    pub left_stick: (i8, i8),
    /// Right stick after deadzone/curve/sensitivity
    pub right_stick: (i8, i8),
    /// Left trigger after processing
    pub left_trigger: u8,
    /// Right trigger after processing
    pub right_trigger: u8,
}

impl ProcessedState {
    /// Create a processed state from raw input and profile
    pub fn from_raw(raw: ControllerState, profile: &Profile) -> Self {
        // Apply stick settings
        let (lx, ly) = profile
            .left_stick
            .apply(raw.left_stick_x, raw.left_stick_y);
        let (rx, ry) = profile
            .right_stick
            .apply(raw.right_stick_x, raw.right_stick_y);

        // Apply stick mapping (inversions/swaps)
        let (lx, ly, rx, ry) = profile.stick_mapping.apply(lx, ly, rx, ry);

        // Apply trigger settings
        let lt = profile.left_trigger.apply(raw.l2);
        let rt = profile.right_trigger.apply(raw.r2);

        Self {
            raw,
            left_stick: (lx, ly),
            right_stick: (rx, ry),
            left_trigger: lt,
            right_trigger: rt,
        }
    }

    /// Get a ControllerState with the processed values
    pub fn to_controller_state(&self) -> ControllerState {
        let mut state = self.raw.clone();
        state.left_stick_x = self.left_stick.0;
        state.left_stick_y = self.left_stick.1;
        state.right_stick_x = self.right_stick.0;
        state.right_stick_y = self.right_stick.1;
        state.l2 = self.left_trigger;
        state.r2 = self.right_trigger;
        state
    }
}

/// Active controller session
#[derive(Debug)]
pub struct ControllerSession {
    /// Controller information
    pub info: ControllerInfo,
    /// Currently active profile
    pub profile: Profile,
    /// Last input state
    pub last_state: Option<ControllerState>,
    /// Session statistics
    pub stats: SessionStats,
}

/// Session statistics for monitoring
#[derive(Debug, Clone, Default)]
pub struct SessionStats {
    /// Total input polls
    pub poll_count: u64,
    /// Successful reads
    pub success_count: u64,
    /// Failed reads
    pub error_count: u64,
    /// Virtual controller updates sent
    pub output_count: u64,
}

impl ControllerSession {
    /// Create a new session for a controller
    pub fn new(info: ControllerInfo, profile: Profile) -> Self {
        Self {
            info,
            profile,
            last_state: None,
            stats: SessionStats::default(),
        }
    }

    /// Update the profile
    pub fn set_profile(&mut self, profile: Profile) {
        self.profile = profile;
    }

    /// Process a raw input state
    pub fn process(&self, raw: ControllerState) -> ProcessedState {
        ProcessedState::from_raw(raw, &self.profile)
    }

    /// Record a successful poll
    pub fn record_success(&mut self, state: ControllerState) {
        self.last_state = Some(state);
        self.stats.poll_count += 1;
        self.stats.success_count += 1;
    }

    /// Record a failed poll
    pub fn record_error(&mut self) {
        self.stats.poll_count += 1;
        self.stats.error_count += 1;
    }

    /// Record an output update
    pub fn record_output(&mut self) {
        self.stats.output_count += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_service_config_default() {
        let config = ServiceConfig::default();
        assert_eq!(config.poll_rate, 250);
        assert!(config.xbox_emulation);
        assert!(config.auto_reconnect);
    }

    #[test]
    fn test_service_config_poll_interval() {
        let config = ServiceConfig {
            poll_rate: 1000,
            ..Default::default()
        };
        assert_eq!(config.poll_interval(), Duration::from_micros(1000));
    }

    #[test]
    fn test_processed_state_from_raw_applies_deadzone() {
        let mut profile = Profile::default();
        profile.left_stick.deadzone = 0.5; // 50% deadzone

        let raw = ControllerState {
            left_stick_x: 30, // ~24% - within deadzone
            left_stick_y: 30,
            ..Default::default()
        };

        let processed = ProcessedState::from_raw(raw, &profile);
        assert_eq!(processed.left_stick, (0, 0)); // Should be zeroed
    }

    #[test]
    fn test_processed_state_from_raw_applies_trigger_settings() {
        let mut profile = Profile::default();
        profile.left_trigger.deadzone = 50;

        let raw = ControllerState {
            l2: 30, // Below deadzone
            r2: 100,
            ..Default::default()
        };

        let processed = ProcessedState::from_raw(raw, &profile);
        assert_eq!(processed.left_trigger, 0); // Below deadzone
        assert!(processed.right_trigger > 0);
    }

    #[test]
    fn test_controller_session_new() {
        let info = ControllerInfo {
            path: "test".to_string(),
            name: "DualSense Controller".to_string(),
            controller_type: ControllerType::DualSense,
            connection: ConnectionType::Usb,
            vendor_id: 0x054C,
            product_id: 0x0CE6,
        };
        let profile = Profile::default();

        let session = ControllerSession::new(info, profile);
        assert!(session.last_state.is_none());
        assert_eq!(session.stats.poll_count, 0);
    }

    #[test]
    fn test_controller_session_record_stats() {
        let info = ControllerInfo {
            path: "test".to_string(),
            name: "DualSense Controller".to_string(),
            controller_type: ControllerType::DualSense,
            connection: ConnectionType::Usb,
            vendor_id: 0x054C,
            product_id: 0x0CE6,
        };
        let mut session = ControllerSession::new(info, Profile::default());

        session.record_success(ControllerState::default());
        session.record_success(ControllerState::default());
        session.record_error();
        session.record_output();

        assert_eq!(session.stats.poll_count, 3);
        assert_eq!(session.stats.success_count, 2);
        assert_eq!(session.stats.error_count, 1);
        assert_eq!(session.stats.output_count, 1);
    }

    #[test]
    fn test_processed_state_to_controller_state() {
        let raw = ControllerState {
            cross: true,
            left_stick_x: 100,
            l2: 200,
            ..Default::default()
        };

        let processed = ProcessedState {
            raw: raw.clone(),
            left_stick: (50, 50),
            right_stick: (0, 0),
            left_trigger: 100,
            right_trigger: 0,
        };

        let output = processed.to_controller_state();
        assert!(output.cross); // Buttons unchanged
        assert_eq!(output.left_stick_x, 50); // Stick processed
        assert_eq!(output.l2, 100); // Trigger processed
    }
}
