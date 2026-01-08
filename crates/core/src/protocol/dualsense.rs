//! DualSense protocol parsing
//!
//! DualSense USB report format (64 bytes):
//! - Byte 0: Report ID (0x01 for USB)
//! - Byte 1: Left stick X (0-255, 128 = center)
//! - Byte 2: Left stick Y (0-255, 128 = center)
//! - Byte 3: Right stick X (0-255, 128 = center)
//! - Byte 4: Right stick Y (0-255, 128 = center)
//! - Byte 5: L2 trigger (0-255)
//! - Byte 6: R2 trigger (0-255)
//! - Byte 7: Sequence counter
//! - Byte 8: D-pad + face buttons
//! - Byte 9: Shoulder + menu buttons
//! - Byte 10: PS + touchpad + mute + extra buttons
//! - Bytes 11-14: Reserved/timestamp
//! - Bytes 15-20: Gyro (X, Y, Z as i16 little-endian)
//! - Bytes 21-26: Accelerometer (X, Y, Z as i16 little-endian)
//! - Bytes 27-32: Touchpad data
//! - Byte 33-36: Adaptive trigger feedback data

use super::state::ControllerState;
use thiserror::Error;

/// Minimum size for a valid DualSense USB input report
pub const DUALSENSE_USB_REPORT_SIZE: usize = 64;

/// Minimum size for a valid DualSense Bluetooth input report
pub const DUALSENSE_BT_REPORT_SIZE: usize = 78;

/// DualSense USB report ID
pub const DUALSENSE_USB_REPORT_ID: u8 = 0x01;

/// DualSense Bluetooth report ID
pub const DUALSENSE_BT_REPORT_ID: u8 = 0x31;

/// Errors that can occur during DualSense parsing
#[derive(Error, Debug, PartialEq)]
pub enum DualSenseParseError {
    #[error("Report too short: expected at least {expected} bytes, got {actual}")]
    ReportTooShort { expected: usize, actual: usize },
    #[error("Invalid report ID: expected {expected:#04x}, got {actual:#04x}")]
    InvalidReportId { expected: u8, actual: u8 },
}

/// Parse a DualSense USB input report into a ControllerState
pub fn parse_dualsense_usb_report(report: &[u8]) -> Result<ControllerState, DualSenseParseError> {
    // Validate report length
    if report.len() < DUALSENSE_USB_REPORT_SIZE {
        return Err(DualSenseParseError::ReportTooShort {
            expected: DUALSENSE_USB_REPORT_SIZE,
            actual: report.len(),
        });
    }

    // Validate report ID
    if report[0] != DUALSENSE_USB_REPORT_ID {
        return Err(DualSenseParseError::InvalidReportId {
            expected: DUALSENSE_USB_REPORT_ID,
            actual: report[0],
        });
    }

    // Parse sticks (convert 0-255 to -128 to 127)
    let left_stick_x = (report[1] as i16 - 128) as i8;
    let left_stick_y = (report[2] as i16 - 128) as i8;
    let right_stick_x = (report[3] as i16 - 128) as i8;
    let right_stick_y = (report[4] as i16 - 128) as i8;

    // Parse analog triggers (bytes 5 and 6 for DualSense)
    let l2 = report[5];
    let r2 = report[6];

    // Parse d-pad and face buttons from byte 8
    let buttons1 = report[8];
    let dpad_value = buttons1 & 0x0F;
    let (dpad_up, dpad_down, dpad_left, dpad_right) = parse_dpad(dpad_value);
    let square = (buttons1 & 0x10) != 0;
    let cross = (buttons1 & 0x20) != 0;
    let circle = (buttons1 & 0x40) != 0;
    let triangle = (buttons1 & 0x80) != 0;

    // Parse shoulder and menu buttons from byte 9
    let buttons2 = report[9];
    let l1 = (buttons2 & 0x01) != 0;
    let r1 = (buttons2 & 0x02) != 0;
    let l2_button = (buttons2 & 0x04) != 0;
    let r2_button = (buttons2 & 0x08) != 0;
    let share = (buttons2 & 0x10) != 0; // "Create" on DualSense
    let options = (buttons2 & 0x20) != 0;
    let l3 = (buttons2 & 0x40) != 0;
    let r3 = (buttons2 & 0x80) != 0;

    // Parse PS, touchpad, and mute from byte 10
    let buttons3 = report[10];
    let ps = (buttons3 & 0x01) != 0;
    let touchpad_click = (buttons3 & 0x02) != 0;
    let mute = (buttons3 & 0x04) != 0;

    // Parse battery status from byte 53
    // Lower 4 bits: level (0-10), Bit 4: charging
    let battery_byte = report[53];
    let battery_raw = battery_byte & 0x0F;
    let battery_level = battery_raw.min(10) * 10; // Convert 0-10 to 0-100
    let battery_charging = (battery_byte & 0x10) != 0;

    Ok(ControllerState {
        // Face buttons
        cross,
        circle,
        square,
        triangle,

        // D-pad
        dpad_up,
        dpad_down,
        dpad_left,
        dpad_right,

        // Shoulder buttons
        l1,
        r1,
        l2_button,
        r2_button,

        // Triggers
        l2,
        r2,

        // Thumbstick buttons
        l3,
        r3,

        // Menu buttons
        share,
        options,
        ps,
        touchpad_click,
        mute,

        // Sticks
        left_stick_x,
        left_stick_y,
        right_stick_x,
        right_stick_y,

        // Battery
        battery_level,
        battery_charging,

        // Touchpad and motion - not parsed yet
        ..Default::default()
    })
}

/// Parse a DualSense Bluetooth input report into a ControllerState
///
/// Bluetooth reports are 78 bytes with report ID 0x31.
/// Data offsets are shifted by 1 byte compared to USB (after a flags byte).
pub fn parse_dualsense_bt_report(report: &[u8]) -> Result<ControllerState, DualSenseParseError> {
    // Validate report length
    if report.len() < DUALSENSE_BT_REPORT_SIZE {
        return Err(DualSenseParseError::ReportTooShort {
            expected: DUALSENSE_BT_REPORT_SIZE,
            actual: report.len(),
        });
    }

    // Validate report ID
    if report[0] != DUALSENSE_BT_REPORT_ID {
        return Err(DualSenseParseError::InvalidReportId {
            expected: DUALSENSE_BT_REPORT_ID,
            actual: report[0],
        });
    }

    // Bluetooth has a flags byte at position 1, so data starts at byte 2
    // Parse sticks (convert 0-255 to -128 to 127)
    let left_stick_x = (report[2] as i16 - 128) as i8;
    let left_stick_y = (report[3] as i16 - 128) as i8;
    let right_stick_x = (report[4] as i16 - 128) as i8;
    let right_stick_y = (report[5] as i16 - 128) as i8;

    // Parse analog triggers (offset by 1 from USB)
    let l2 = report[6];
    let r2 = report[7];

    // Parse d-pad and face buttons from byte 9 (offset by 1)
    let buttons1 = report[9];
    let dpad_value = buttons1 & 0x0F;
    let (dpad_up, dpad_down, dpad_left, dpad_right) = parse_dpad(dpad_value);
    let square = (buttons1 & 0x10) != 0;
    let cross = (buttons1 & 0x20) != 0;
    let circle = (buttons1 & 0x40) != 0;
    let triangle = (buttons1 & 0x80) != 0;

    // Parse shoulder and menu buttons from byte 10
    let buttons2 = report[10];
    let l1 = (buttons2 & 0x01) != 0;
    let r1 = (buttons2 & 0x02) != 0;
    let l2_button = (buttons2 & 0x04) != 0;
    let r2_button = (buttons2 & 0x08) != 0;
    let share = (buttons2 & 0x10) != 0;
    let options = (buttons2 & 0x20) != 0;
    let l3 = (buttons2 & 0x40) != 0;
    let r3 = (buttons2 & 0x80) != 0;

    // Parse PS, touchpad, and mute from byte 11
    let buttons3 = report[11];
    let ps = (buttons3 & 0x01) != 0;
    let touchpad_click = (buttons3 & 0x02) != 0;
    let mute = (buttons3 & 0x04) != 0;

    // Parse battery status from byte 54 (offset by 1 from USB's byte 53)
    // Lower 4 bits: level (0-10), Bit 4: charging
    let battery_byte = report[54];
    let battery_raw = battery_byte & 0x0F;
    let battery_level = battery_raw.min(10) * 10;
    let battery_charging = (battery_byte & 0x10) != 0;

    Ok(ControllerState {
        cross,
        circle,
        square,
        triangle,
        dpad_up,
        dpad_down,
        dpad_left,
        dpad_right,
        l1,
        r1,
        l2_button,
        r2_button,
        l2,
        r2,
        l3,
        r3,
        share,
        options,
        ps,
        touchpad_click,
        mute,
        left_stick_x,
        left_stick_y,
        right_stick_x,
        right_stick_y,
        battery_level,
        battery_charging,
        ..Default::default()
    })
}

/// Parse D-pad value (4-bit) into individual button states
/// Returns (up, down, left, right)
fn parse_dpad(dpad_value: u8) -> (bool, bool, bool, bool) {
    match dpad_value {
        0 => (true, false, false, false),  // Up
        1 => (true, false, false, true),   // Up-Right
        2 => (false, false, false, true),  // Right
        3 => (false, true, false, true),   // Down-Right
        4 => (false, true, false, false),  // Down
        5 => (false, true, true, false),   // Down-Left
        6 => (false, false, true, false),  // Left
        7 => (true, false, true, false),   // Up-Left
        _ => (false, false, false, false), // Neutral or invalid
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    /// Create a valid DualSense USB report with default/neutral values
    fn create_neutral_dualsense_report() -> [u8; 64] {
        let mut report = [0u8; 64];
        report[0] = DUALSENSE_USB_REPORT_ID; // Report ID
        report[1] = 128; // Left stick X center
        report[2] = 128; // Left stick Y center
        report[3] = 128; // Right stick X center
        report[4] = 128; // Right stick Y center
        report[5] = 0x00; // L2 not pressed
        report[6] = 0x00; // R2 not pressed
        report[7] = 0x00; // Sequence counter
        report[8] = 0x08; // D-pad neutral (value 8 = no direction)
        report[9] = 0x00; // No shoulder/menu buttons
        report[10] = 0x00; // No PS/touchpad/mute
        report
    }

    #[test]
    fn test_parse_dualsense_report_too_short() {
        // Given a report that's too short
        let short_report = [0x01u8; 10];

        // When we try to parse it
        let result = parse_dualsense_usb_report(&short_report);

        // Then it should fail with ReportTooShort error
        assert_eq!(
            result,
            Err(DualSenseParseError::ReportTooShort {
                expected: DUALSENSE_USB_REPORT_SIZE,
                actual: 10
            })
        );
    }

    #[test]
    fn test_parse_dualsense_invalid_report_id() {
        // Given a report with wrong report ID
        let mut report = create_neutral_dualsense_report();
        report[0] = 0xFF; // Invalid report ID

        // When we try to parse it
        let result = parse_dualsense_usb_report(&report);

        // Then it should fail with InvalidReportId error
        assert_eq!(
            result,
            Err(DualSenseParseError::InvalidReportId {
                expected: DUALSENSE_USB_REPORT_ID,
                actual: 0xFF
            })
        );
    }

    #[test]
    fn test_parse_dualsense_neutral_sticks() {
        // Given a report with centered sticks
        let report = create_neutral_dualsense_report();

        // When we parse it
        let state = parse_dualsense_usb_report(&report).unwrap();

        // Then stick values should be centered (0 in our -128 to 127 range)
        assert_eq!(state.left_stick_x, 0);
        assert_eq!(state.left_stick_y, 0);
        assert_eq!(state.right_stick_x, 0);
        assert_eq!(state.right_stick_y, 0);
    }

    #[test]
    fn test_parse_dualsense_stick_full_left() {
        // Given a report with left stick pushed fully left
        let mut report = create_neutral_dualsense_report();
        report[1] = 0; // Left stick X at minimum

        // When we parse it
        let state = parse_dualsense_usb_report(&report).unwrap();

        // Then left stick X should be at minimum (-128)
        assert_eq!(state.left_stick_x, -128);
    }

    #[test]
    fn test_parse_dualsense_stick_full_right() {
        // Given a report with left stick pushed fully right
        let mut report = create_neutral_dualsense_report();
        report[1] = 255; // Left stick X at maximum

        // When we parse it
        let state = parse_dualsense_usb_report(&report).unwrap();

        // Then left stick X should be at maximum (127)
        assert_eq!(state.left_stick_x, 127);
    }

    #[test]
    fn test_parse_dualsense_cross_button_pressed() {
        // Given a report with Cross button pressed
        // Cross is bit 5 of byte 8 (combined with d-pad in low nibble)
        let mut report = create_neutral_dualsense_report();
        report[8] = 0x08 | (1 << 5); // D-pad neutral + Cross pressed

        // When we parse it
        let state = parse_dualsense_usb_report(&report).unwrap();

        // Then cross should be pressed
        assert!(state.cross);
        assert!(!state.circle);
        assert!(!state.square);
        assert!(!state.triangle);
    }

    #[test]
    fn test_parse_dualsense_circle_button_pressed() {
        // Given a report with Circle button pressed
        let mut report = create_neutral_dualsense_report();
        report[8] = 0x08 | (1 << 6); // D-pad neutral + Circle pressed

        // When we parse it
        let state = parse_dualsense_usb_report(&report).unwrap();

        // Then circle should be pressed
        assert!(!state.cross);
        assert!(state.circle);
    }

    #[test]
    fn test_parse_dualsense_square_button_pressed() {
        // Given a report with Square button pressed
        let mut report = create_neutral_dualsense_report();
        report[8] = 0x08 | (1 << 4); // D-pad neutral + Square pressed

        // When we parse it
        let state = parse_dualsense_usb_report(&report).unwrap();

        // Then square should be pressed
        assert!(state.square);
    }

    #[test]
    fn test_parse_dualsense_triangle_button_pressed() {
        // Given a report with Triangle button pressed
        let mut report = create_neutral_dualsense_report();
        report[8] = 0x08 | (1 << 7); // D-pad neutral + Triangle pressed

        // When we parse it
        let state = parse_dualsense_usb_report(&report).unwrap();

        // Then triangle should be pressed
        assert!(state.triangle);
    }

    #[test]
    fn test_parse_dualsense_dpad_up() {
        // Given a report with D-pad up pressed
        let mut report = create_neutral_dualsense_report();
        report[8] = 0x00; // D-pad up (value 0)

        // When we parse it
        let state = parse_dualsense_usb_report(&report).unwrap();

        // Then only dpad_up should be pressed
        assert!(state.dpad_up);
        assert!(!state.dpad_down);
        assert!(!state.dpad_left);
        assert!(!state.dpad_right);
    }

    #[test]
    fn test_parse_dualsense_dpad_down() {
        // Given a report with D-pad down pressed
        let mut report = create_neutral_dualsense_report();
        report[8] = 0x04; // D-pad down (value 4)

        // When we parse it
        let state = parse_dualsense_usb_report(&report).unwrap();

        // Then only dpad_down should be pressed
        assert!(!state.dpad_up);
        assert!(state.dpad_down);
    }

    #[test]
    fn test_parse_dualsense_l1_pressed() {
        // Given a report with L1 pressed
        let mut report = create_neutral_dualsense_report();
        report[9] = 0x01; // L1

        // When we parse it
        let state = parse_dualsense_usb_report(&report).unwrap();

        // Then L1 should be pressed
        assert!(state.l1);
        assert!(!state.r1);
    }

    #[test]
    fn test_parse_dualsense_r1_pressed() {
        // Given a report with R1 pressed
        let mut report = create_neutral_dualsense_report();
        report[9] = 0x02; // R1

        // When we parse it
        let state = parse_dualsense_usb_report(&report).unwrap();

        // Then R1 should be pressed
        assert!(!state.l1);
        assert!(state.r1);
    }

    #[test]
    fn test_parse_dualsense_l2_analog() {
        // Given a report with L2 half pressed
        let mut report = create_neutral_dualsense_report();
        report[5] = 128; // L2 analog value (byte 5 for DualSense)

        // When we parse it
        let state = parse_dualsense_usb_report(&report).unwrap();

        // Then L2 should have the analog value
        assert_eq!(state.l2, 128);
    }

    #[test]
    fn test_parse_dualsense_r2_analog() {
        // Given a report with R2 fully pressed
        let mut report = create_neutral_dualsense_report();
        report[6] = 255; // R2 analog value (byte 6 for DualSense)

        // When we parse it
        let state = parse_dualsense_usb_report(&report).unwrap();

        // Then R2 should have the analog value
        assert_eq!(state.r2, 255);
    }

    #[test]
    fn test_parse_dualsense_l3_pressed() {
        // Given a report with L3 pressed
        let mut report = create_neutral_dualsense_report();
        report[9] = 0x40; // L3

        // When we parse it
        let state = parse_dualsense_usb_report(&report).unwrap();

        // Then L3 should be pressed
        assert!(state.l3);
    }

    #[test]
    fn test_parse_dualsense_r3_pressed() {
        // Given a report with R3 pressed
        let mut report = create_neutral_dualsense_report();
        report[9] = 0x80; // R3

        // When we parse it
        let state = parse_dualsense_usb_report(&report).unwrap();

        // Then R3 should be pressed
        assert!(state.r3);
    }

    #[test]
    fn test_parse_dualsense_create_pressed() {
        // Given a report with Create (Share) pressed
        let mut report = create_neutral_dualsense_report();
        report[9] = 0x10; // Create

        // When we parse it
        let state = parse_dualsense_usb_report(&report).unwrap();

        // Then Share should be pressed
        assert!(state.share);
    }

    #[test]
    fn test_parse_dualsense_options_pressed() {
        // Given a report with Options pressed
        let mut report = create_neutral_dualsense_report();
        report[9] = 0x20; // Options

        // When we parse it
        let state = parse_dualsense_usb_report(&report).unwrap();

        // Then Options should be pressed
        assert!(state.options);
    }

    #[test]
    fn test_parse_dualsense_ps_button_pressed() {
        // Given a report with PS button pressed
        let mut report = create_neutral_dualsense_report();
        report[10] = 0x01; // PS button

        // When we parse it
        let state = parse_dualsense_usb_report(&report).unwrap();

        // Then PS should be pressed
        assert!(state.ps);
    }

    #[test]
    fn test_parse_dualsense_touchpad_click() {
        // Given a report with touchpad clicked
        let mut report = create_neutral_dualsense_report();
        report[10] = 0x02; // Touchpad click

        // When we parse it
        let state = parse_dualsense_usb_report(&report).unwrap();

        // Then touchpad_click should be pressed
        assert!(state.touchpad_click);
    }

    #[test]
    fn test_parse_dualsense_mute_button_pressed() {
        // Given a report with mute button pressed (DualSense exclusive)
        let mut report = create_neutral_dualsense_report();
        report[10] = 0x04; // Mute button

        // When we parse it
        let state = parse_dualsense_usb_report(&report).unwrap();

        // Then mute should be pressed
        assert!(state.mute);
    }

    #[test]
    fn test_parse_dualsense_battery_half_charged() {
        // Given a report with 50% battery
        let mut report = create_neutral_dualsense_report();
        report[53] = 0x05; // Battery level 5 (50%), not charging

        // When we parse it
        let state = parse_dualsense_usb_report(&report).unwrap();

        // Then battery should be 50%, not charging
        assert_eq!(state.battery_level, 50);
        assert!(!state.battery_charging);
    }

    #[test]
    fn test_parse_dualsense_battery_charging() {
        // Given a report with battery charging
        let mut report = create_neutral_dualsense_report();
        report[53] = 0x18; // Battery level 8 (80%), charging (bit 4 set)

        // When we parse it
        let state = parse_dualsense_usb_report(&report).unwrap();

        // Then battery should be 80%, charging
        assert_eq!(state.battery_level, 80);
        assert!(state.battery_charging);
    }

    #[test]
    fn test_parse_dualsense_battery_full() {
        // Given a report with full battery
        let mut report = create_neutral_dualsense_report();
        report[53] = 0x0A; // Battery level 10 (100%)

        // When we parse it
        let state = parse_dualsense_usb_report(&report).unwrap();

        // Then battery should be 100%
        assert_eq!(state.battery_level, 100);
    }
}
