//! Controller emulation service
//!
//! This module provides the EmulationService which handles:
//! - Reading input from a physical PlayStation controller
//! - Processing input through the profile system
//! - Sending output to a virtual Xbox 360 controller via ViGEmBus

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::hid::{ControllerInfo, HidDevice, HidDeviceError};
use crate::profile::Profile;
use crate::protocol::ControllerState;

use super::{ButtonActionState, ProcessedState, ServiceConfig};

/// Emulation status information
#[derive(Debug, Clone)]
pub struct EmulationStatus {
    /// Whether emulation is currently running
    pub running: bool,
    /// Controller path being emulated
    pub controller_path: String,
    /// Total input frames processed
    pub frames_processed: u64,
    /// Average poll rate (actual)
    pub actual_poll_rate: f64,
    /// Last battery level read
    pub battery_level: u8,
    /// Whether the controller is charging
    pub battery_charging: bool,
    /// Errors encountered
    pub error_count: u64,
}

/// Handle to control a running emulation session
#[derive(Clone)]
pub struct EmulationHandle {
    stop_flag: Arc<AtomicBool>,
}

impl EmulationHandle {
    /// Stop the emulation
    pub fn stop(&self) {
        self.stop_flag.store(true, Ordering::Relaxed);
    }

    /// Check if emulation is running
    pub fn is_running(&self) -> bool {
        !self.stop_flag.load(Ordering::Relaxed)
    }
}

/// Result of an emulation tick
pub struct EmulationTick {
    /// The raw controller state read
    pub raw_state: ControllerState,
    /// The processed state after profile application
    pub processed_state: ProcessedState,
}

/// Emulation session - reads from HID, processes, ready to send to ViGEm
pub struct EmulationSession {
    hid_device: HidDevice,
    profile: Profile,
    button_state: ButtonActionState,
    config: ServiceConfig,
    // Statistics
    frames: u64,
    errors: u64,
    start_time: Instant,
    last_state: Option<ControllerState>,
}

impl EmulationSession {
    /// Create a new emulation session for a controller
    pub fn new(
        controller_info: &ControllerInfo,
        profile: Profile,
        config: ServiceConfig,
    ) -> Result<Self, HidDeviceError> {
        let hid_device = HidDevice::open(controller_info)?;

        Ok(Self {
            hid_device,
            profile,
            button_state: ButtonActionState::default(),
            config,
            frames: 0,
            errors: 0,
            start_time: Instant::now(),
            last_state: None,
        })
    }

    /// Read and process one frame of input
    ///
    /// Returns None if no data is available (non-blocking)
    pub fn tick(&mut self) -> Result<Option<EmulationTick>, HidDeviceError> {
        match self.hid_device.read_state() {
            Ok(Some(raw_state)) => {
                self.frames += 1;
                self.last_state = Some(raw_state.clone());

                // Process the raw state through the profile
                let processed_state = ProcessedState::from_raw(raw_state.clone(), &self.profile);

                Ok(Some(EmulationTick {
                    raw_state,
                    processed_state,
                }))
            }
            Ok(None) => Ok(None), // No data available
            Err(e) => {
                self.errors += 1;
                Err(e)
            }
        }
    }

    /// Read and process one frame with timeout
    pub fn tick_timeout(&mut self, timeout_ms: i32) -> Result<EmulationTick, HidDeviceError> {
        match self.hid_device.read_state_timeout(timeout_ms) {
            Ok(raw_state) => {
                self.frames += 1;
                self.last_state = Some(raw_state.clone());

                let processed_state = ProcessedState::from_raw(raw_state.clone(), &self.profile);

                Ok(EmulationTick {
                    raw_state,
                    processed_state,
                })
            }
            Err(e) => {
                self.errors += 1;
                Err(e)
            }
        }
    }

    /// Get the current profile
    pub fn profile(&self) -> &Profile {
        &self.profile
    }

    /// Update the profile
    pub fn set_profile(&mut self, profile: Profile) {
        self.profile = profile;
        self.button_state.reset();
    }

    /// Get the button action state (for toggle/turbo)
    pub fn button_state(&self) -> &ButtonActionState {
        &self.button_state
    }

    /// Get mutable button action state
    pub fn button_state_mut(&mut self) -> &mut ButtonActionState {
        &mut self.button_state
    }

    /// Get the poll interval from config
    pub fn poll_interval(&self) -> Duration {
        self.config.poll_interval()
    }

    /// Get current statistics
    pub fn stats(&self) -> EmulationStats {
        let elapsed = self.start_time.elapsed();
        let actual_rate = if elapsed.as_secs_f64() > 0.0 {
            self.frames as f64 / elapsed.as_secs_f64()
        } else {
            0.0
        };

        EmulationStats {
            frames: self.frames,
            errors: self.errors,
            elapsed,
            actual_poll_rate: actual_rate,
        }
    }

    /// Get the last controller state (for battery info, etc.)
    pub fn last_state(&self) -> Option<&ControllerState> {
        self.last_state.as_ref()
    }
}

/// Statistics from an emulation session
#[derive(Debug, Clone)]
pub struct EmulationStats {
    /// Total frames processed
    pub frames: u64,
    /// Total errors
    pub errors: u64,
    /// Time elapsed
    pub elapsed: Duration,
    /// Actual poll rate achieved
    pub actual_poll_rate: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_emulation_handle_stop() {
        let stop_flag = Arc::new(AtomicBool::new(false));
        let handle = EmulationHandle {
            stop_flag: stop_flag.clone(),
        };

        assert!(handle.is_running());
        handle.stop();
        assert!(!handle.is_running());
    }

    #[test]
    fn test_emulation_status_default_values() {
        let status = EmulationStatus {
            running: false,
            controller_path: String::new(),
            frames_processed: 0,
            actual_poll_rate: 0.0,
            battery_level: 0,
            battery_charging: false,
            error_count: 0,
        };

        assert!(!status.running);
        assert_eq!(status.frames_processed, 0);
    }
}
