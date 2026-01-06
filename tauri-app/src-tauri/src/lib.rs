//! DualControl Tauri Application
//!
//! This module provides the Tauri IPC commands and application state
//! for the DualControl UI.

use dualcontrol_core::{
    enumerate_controllers, ControllerInfo, ControllerType, Profile,
    AdaptiveTriggerEffect, LightbarColor, PlayerLeds,
};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use tauri::State;

/// Application state shared across IPC commands
pub struct AppState {
    /// Currently active profile
    pub active_profile: Mutex<Profile>,
    /// List of available profiles
    pub profiles: Mutex<Vec<Profile>>,
    /// Connected controllers
    pub controllers: Mutex<Vec<ControllerInfo>>,
    /// Whether ViGEmBus is available
    pub vigem_available: Mutex<bool>,
}

impl Default for AppState {
    fn default() -> Self {
        // Create default profiles
        let profiles = vec![
            Profile::default(),
            Profile::fps_preset(),
            Profile::racing_preset(),
        ];

        // Check ViGEmBus availability
        let vigem_available = dualcontrol_vigem::VigemBus::is_available();

        Self {
            active_profile: Mutex::new(Profile::default()),
            profiles: Mutex::new(profiles),
            controllers: Mutex::new(Vec::new()),
            vigem_available: Mutex::new(vigem_available),
        }
    }
}

/// Controller info returned to the frontend
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ControllerInfoDto {
    pub name: String,
    pub controller_type: String,
    pub connection_type: String,
    pub serial: Option<String>,
}

impl From<&ControllerInfo> for ControllerInfoDto {
    fn from(info: &ControllerInfo) -> Self {
        Self {
            name: format!("{:?}", info.controller_type),
            controller_type: match info.controller_type {
                ControllerType::DualShock4 => "DualShock 4".to_string(),
                ControllerType::DualSense => "DualSense".to_string(),
                ControllerType::DualSenseEdge => "DualSense Edge".to_string(),
            },
            connection_type: format!("{:?}", info.connection_type),
            serial: info.serial_number.clone(),
        }
    }
}

/// Profile info returned to the frontend
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfileDto {
    pub name: String,
    pub description: String,
}

impl From<&Profile> for ProfileDto {
    fn from(profile: &Profile) -> Self {
        Self {
            name: profile.name.clone(),
            description: profile.description.clone(),
        }
    }
}

/// System status returned to the frontend
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemStatus {
    pub vigem_available: bool,
    pub controller_count: usize,
    pub active_profile: String,
}

// ========== IPC Commands ==========

/// Get the current system status
#[tauri::command]
fn get_status(state: State<AppState>) -> SystemStatus {
    let vigem = *state.vigem_available.lock().unwrap();
    let controllers = state.controllers.lock().unwrap();
    let profile = state.active_profile.lock().unwrap();

    SystemStatus {
        vigem_available: vigem,
        controller_count: controllers.len(),
        active_profile: profile.name.clone(),
    }
}

/// Scan for connected controllers
#[tauri::command]
fn scan_controllers(state: State<AppState>) -> Vec<ControllerInfoDto> {
    let found = enumerate_controllers().unwrap_or_default();
    let dtos: Vec<ControllerInfoDto> = found.iter().map(ControllerInfoDto::from).collect();

    // Update state
    *state.controllers.lock().unwrap() = found;

    dtos
}

/// Get list of available profiles
#[tauri::command]
fn get_profiles(state: State<AppState>) -> Vec<ProfileDto> {
    let profiles = state.profiles.lock().unwrap();
    profiles.iter().map(ProfileDto::from).collect()
}

/// Get the active profile
#[tauri::command]
fn get_active_profile(state: State<AppState>) -> Profile {
    state.active_profile.lock().unwrap().clone()
}

/// Set the active profile by name
#[tauri::command]
fn set_active_profile(state: State<AppState>, name: String) -> Result<(), String> {
    let profiles = state.profiles.lock().unwrap();
    let profile = profiles
        .iter()
        .find(|p| p.name == name)
        .cloned()
        .ok_or_else(|| format!("Profile '{}' not found", name))?;

    *state.active_profile.lock().unwrap() = profile;
    Ok(())
}

/// Save a profile
#[tauri::command]
fn save_profile(state: State<AppState>, profile: Profile) -> Result<(), String> {
    let mut profiles = state.profiles.lock().unwrap();

    // Update existing or add new
    if let Some(existing) = profiles.iter_mut().find(|p| p.name == profile.name) {
        *existing = profile;
    } else {
        profiles.push(profile);
    }

    Ok(())
}

/// Delete a profile by name
#[tauri::command]
fn delete_profile(state: State<AppState>, name: String) -> Result<(), String> {
    let mut profiles = state.profiles.lock().unwrap();
    let initial_len = profiles.len();
    profiles.retain(|p| p.name != name);

    if profiles.len() == initial_len {
        return Err(format!("Profile '{}' not found", name));
    }

    // Ensure at least default profile exists
    if profiles.is_empty() {
        profiles.push(Profile::default());
    }

    Ok(())
}

/// Set lightbar color for a controller
#[tauri::command]
fn set_lightbar(red: u8, green: u8, blue: u8) -> Result<(), String> {
    // This would send the color to the controller via HID
    // For now, just validate and return success
    let _color = LightbarColor::new(red, green, blue);
    Ok(())
}

/// Set adaptive trigger effect
#[tauri::command]
fn set_trigger_effect(
    trigger: String,
    effect_type: String,
    params: serde_json::Value,
) -> Result<(), String> {
    let _effect = match effect_type.as_str() {
        "off" => AdaptiveTriggerEffect::Off,
        "feedback" => {
            let position = params.get("position").and_then(|v| v.as_u64()).unwrap_or(2) as u8;
            let strength = params.get("strength").and_then(|v| v.as_u64()).unwrap_or(4) as u8;
            AdaptiveTriggerEffect::Feedback { position, strength }
        }
        "weapon" => {
            let start = params.get("start").and_then(|v| v.as_u64()).unwrap_or(2) as u8;
            let end = params.get("end").and_then(|v| v.as_u64()).unwrap_or(5) as u8;
            let strength = params.get("strength").and_then(|v| v.as_u64()).unwrap_or(6) as u8;
            AdaptiveTriggerEffect::Weapon { start, end, strength }
        }
        _ => AdaptiveTriggerEffect::Off,
    };

    let _is_right = trigger == "right";
    // Would apply effect to controller
    Ok(())
}

/// Test rumble motors
#[tauri::command]
fn test_rumble(left: u8, right: u8) -> Result<(), String> {
    // Would send rumble command to controller
    let _ = (left, right);
    Ok(())
}

/// Run the Tauri application
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            get_status,
            scan_controllers,
            get_profiles,
            get_active_profile,
            set_active_profile,
            save_profile,
            delete_profile,
            set_lightbar,
            set_trigger_effect,
            test_rumble,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
