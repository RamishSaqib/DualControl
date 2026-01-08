//! DualControl Core Library
//!
//! This crate provides the core functionality for DualControl:
//! - HID device enumeration and communication
//! - DS4 and DualSense controller protocol parsing
//! - Controller output (LEDs, haptics, adaptive triggers)
//! - Profile management and button remapping
//! - Controller service and processing
//! - Gyro and motion processing

pub mod hid;
pub mod output;
pub mod profile;
pub mod protocol;
pub mod service;

// Re-export commonly used types
pub use hid::{
    compare_controller_lists, controller_type_from_product_id, enumerate_controllers, product_ids,
    ConnectionType, ControllerEvent, ControllerInfo, ControllerType, ControllerWatcher,
    EnumerateError, HidDevice, HidDeviceError, WatcherConfig, SONY_VENDOR_ID,
};
pub use output::{
    AdaptiveTriggerEffect, DualSenseOutput, DualSenseOutputError, LightbarColor, MuteLedMode,
    PlayerLeds,
};
pub use profile::{
    ButtonAction, ButtonMapping, DeadzoneShape, PhysicalButton, Profile, ProfileError, StickCurve,
    StickMapping, StickSettings, TriggerSettings, VirtualButton,
};
pub use protocol::{
    ds4::{parse_dpad, parse_ds4_usb_report, Ds4ParseError},
    dualsense::{parse_dualsense_usb_report, DualSenseParseError},
    ControllerState,
};
pub use service::{
    emulation::{
        EmulationHandle, EmulationSession, EmulationStats, EmulationStatus, EmulationTick,
    },
    ButtonActionState, ControllerSession, ProcessedState, ServiceConfig, ServiceError,
    SessionStats, TurboState,
};
