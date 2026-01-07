//! DualControl Tauri Application
//!
//! This module provides the Tauri IPC commands and application state
//! for the DualControl UI.

use dualcontrol_core::{
    enumerate_controllers, AdaptiveTriggerEffect, ControllerEvent, ControllerInfo, ControllerType,
    ControllerWatcher, LightbarColor, Profile, WatcherConfig,
};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, State};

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
    pub path: String,
    pub name: String,
    pub controller_type: String,
    pub connection_type: String,
}

impl From<&ControllerInfo> for ControllerInfoDto {
    fn from(info: &ControllerInfo) -> Self {
        Self {
            path: info.path.clone(),
            name: info.name.clone(),
            controller_type: match info.controller_type {
                ControllerType::DualShock4 => "DualShock 4".to_string(),
                ControllerType::DualSense => "DualSense".to_string(),
                ControllerType::DualSenseEdge => "DualSense Edge".to_string(),
            },
            connection_type: format!("{:?}", info.connection),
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

/// Event payload for controller connected/disconnected
#[derive(Debug, Clone, Serialize)]
pub struct ControllerEventPayload {
    pub event_type: String,
    pub controller: ControllerInfoDto,
}

/// Event payload for ViGEm status changes
#[derive(Debug, Clone, Serialize)]
pub struct VigemStatusPayload {
    pub available: bool,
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

/// Scan for connected controllers (manual refresh)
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
            AdaptiveTriggerEffect::Weapon {
                start,
                end,
                strength,
            }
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

/// Start the controller watcher background task
fn start_controller_watcher(app_handle: AppHandle) {
    let config = WatcherConfig {
        poll_interval_ms: 1000,
        emit_initial_state: true,
    };

    let (watcher, mut event_rx) = ControllerWatcher::new(config);

    // Spawn the watcher task
    tauri::async_runtime::spawn(async move {
        watcher.watch().await;
    });

    // Spawn the event handler task
    let handle = app_handle.clone();
    tauri::async_runtime::spawn(async move {
        while let Some(event) = event_rx.recv().await {
            let state = handle.state::<AppState>();

            match event {
                ControllerEvent::Connected(info) => {
                    // Update state
                    {
                        let mut controllers = state.controllers.lock().unwrap();
                        if !controllers.iter().any(|c| c.path == info.path) {
                            controllers.push(info.clone());
                        }
                    }

                    // Emit event to frontend
                    let payload = ControllerEventPayload {
                        event_type: "connected".to_string(),
                        controller: ControllerInfoDto::from(&info),
                    };
                    let _ = handle.emit("controller-change", payload);
                }
                ControllerEvent::Disconnected(info) => {
                    // Update state
                    {
                        let mut controllers = state.controllers.lock().unwrap();
                        controllers.retain(|c| c.path != info.path);
                    }

                    // Emit event to frontend
                    let payload = ControllerEventPayload {
                        event_type: "disconnected".to_string(),
                        controller: ControllerInfoDto::from(&info),
                    };
                    let _ = handle.emit("controller-change", payload);
                }
                ControllerEvent::Error(err) => {
                    tracing::warn!("Controller watcher error: {}", err);
                }
            }
        }
    });
}

/// Start the ViGEm status checker background task
fn start_vigem_checker(app_handle: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(5));
        let mut last_status = dualcontrol_vigem::VigemBus::is_available();

        loop {
            interval.tick().await;

            let current_status = dualcontrol_vigem::VigemBus::is_available();

            if current_status != last_status {
                last_status = current_status;

                // Update state
                let state = app_handle.state::<AppState>();
                *state.vigem_available.lock().unwrap() = current_status;

                // Emit event to frontend
                let payload = VigemStatusPayload {
                    available: current_status,
                };
                let _ = app_handle.emit("vigem-status", payload);
            }
        }
    });
}

/// Run the Tauri application
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .manage(AppState::default())
        .setup(|app| {
            let handle = app.handle().clone();
            start_controller_watcher(handle.clone());
            start_vigem_checker(handle);
            Ok(())
        })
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
