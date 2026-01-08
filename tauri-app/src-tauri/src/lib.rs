//! DualControl Tauri Application
//!
//! This module provides the Tauri IPC commands and application state
//! for the DualControl UI.

use dualcontrol_core::{
    enumerate_controllers, AdaptiveTriggerEffect, ButtonActionState, ConnectionType,
    ControllerEvent, ControllerInfo, ControllerType, ControllerWatcher, HidDevice, LightbarColor,
    Profile, WatcherConfig,
};
use dualcontrol_vigem::{VigemBus, Xbox360State};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, State};

/// Handle to a running emulation session
pub struct EmulationHandle {
    /// Stop flag to signal the emulation thread to stop
    pub stop_flag: Arc<AtomicBool>,
    /// Thread handle
    pub thread_handle: Option<thread::JoinHandle<()>>,
    /// Last known battery level (shared with emulation thread)
    pub battery_level: Arc<std::sync::atomic::AtomicU8>,
    /// Last known charging state
    pub battery_charging: Arc<AtomicBool>,
}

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
    /// Custom names for controllers (keyed by device path)
    pub controller_names: Mutex<HashMap<String, String>>,
    /// Path to config directory
    pub config_dir: PathBuf,
    /// Active emulation sessions (keyed by controller path)
    pub emulation_sessions: Mutex<HashMap<String, EmulationHandle>>,
}

impl AppState {
    pub fn new(config_dir: PathBuf) -> Self {
        // Create default profiles
        let profiles = vec![
            Profile::default(),
            Profile::fps_preset(),
            Profile::racing_preset(),
        ];

        // Check ViGEmBus availability
        let vigem_available = dualcontrol_vigem::VigemBus::is_available();

        // Load saved controller names
        let controller_names = load_controller_names(&config_dir);

        Self {
            active_profile: Mutex::new(Profile::default()),
            profiles: Mutex::new(profiles),
            controllers: Mutex::new(Vec::new()),
            vigem_available: Mutex::new(vigem_available),
            controller_names: Mutex::new(controller_names),
            config_dir,
            emulation_sessions: Mutex::new(HashMap::new()),
        }
    }
}

/// Load controller names from config file
fn load_controller_names(config_dir: &std::path::Path) -> HashMap<String, String> {
    let path = config_dir.join("controller_names.json");
    if path.exists() {
        if let Ok(contents) = fs::read_to_string(&path) {
            if let Ok(names) = serde_json::from_str(&contents) {
                return names;
            }
        }
    }
    HashMap::new()
}

/// Save controller names to config file
fn save_controller_names(config_dir: &std::path::Path, names: &HashMap<String, String>) {
    let path = config_dir.join("controller_names.json");
    if let Ok(contents) = serde_json::to_string_pretty(names) {
        let _ = fs::create_dir_all(config_dir);
        let _ = fs::write(path, contents);
    }
}

/// Controller info returned to the frontend
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ControllerInfoDto {
    pub path: String,
    pub name: String,
    pub custom_name: Option<String>,
    pub controller_type: String,
    pub connection_type: String,
}

impl ControllerInfoDto {
    fn from_info(info: &ControllerInfo, custom_name: Option<String>) -> Self {
        Self {
            path: info.path.clone(),
            name: info.name.clone(),
            custom_name,
            controller_type: match info.controller_type {
                ControllerType::DualShock4 => "DualShock 4".to_string(),
                ControllerType::DualSense => "DualSense".to_string(),
                ControllerType::DualSenseEdge => "DualSense Edge".to_string(),
            },
            connection_type: match info.connection {
                ConnectionType::Usb => "USB".to_string(),
                ConnectionType::Bluetooth => "Bluetooth".to_string(),
            },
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

/// Event payload for emulation status updates
#[derive(Debug, Clone, Serialize)]
pub struct EmulationStatusPayload {
    pub controller_path: String,
    pub running: bool,
    pub battery_level: u8,
    pub battery_charging: bool,
    pub frames_processed: u64,
    pub error_count: u64,
}

/// Emulation status returned to frontend
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmulationStatusDto {
    pub controller_path: String,
    pub running: bool,
    pub battery_level: u8,
    pub battery_charging: bool,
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
    let names = state.controller_names.lock().unwrap();
    let dtos: Vec<ControllerInfoDto> = found
        .iter()
        .map(|info| {
            let custom_name = names.get(&info.path).cloned();
            ControllerInfoDto::from_info(info, custom_name)
        })
        .collect();

    // Update state
    drop(names);
    *state.controllers.lock().unwrap() = found;

    dtos
}

/// Rename a controller
#[tauri::command]
fn rename_controller(state: State<AppState>, path: String, name: String) -> Result<(), String> {
    let mut names = state.controller_names.lock().unwrap();
    if name.is_empty() {
        names.remove(&path);
    } else {
        names.insert(path, name);
    }
    save_controller_names(&state.config_dir, &names);
    Ok(())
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

/// Start emulation for a controller
#[tauri::command]
fn start_emulation(
    app_handle: AppHandle,
    state: State<AppState>,
    path: String,
) -> Result<(), String> {
    // Check if already emulating this controller
    {
        let sessions = state.emulation_sessions.lock().unwrap();
        if sessions.contains_key(&path) {
            return Err("Emulation already running for this controller".to_string());
        }
    }

    // Check if ViGEm is available
    if !*state.vigem_available.lock().unwrap() {
        return Err("ViGEmBus is not available. Please install ViGEmBus driver.".to_string());
    }

    // Find the controller info
    let controller_info = {
        let controllers = state.controllers.lock().unwrap();
        controllers
            .iter()
            .find(|c| c.path == path)
            .cloned()
            .ok_or_else(|| "Controller not found".to_string())?
    };

    // Get the active profile
    let profile = state.active_profile.lock().unwrap().clone();

    // Create shared state for emulation thread
    let stop_flag = Arc::new(AtomicBool::new(false));
    let battery_level = Arc::new(std::sync::atomic::AtomicU8::new(0));
    let battery_charging = Arc::new(AtomicBool::new(false));

    let stop_flag_clone = stop_flag.clone();
    let battery_level_clone = battery_level.clone();
    let battery_charging_clone = battery_charging.clone();
    let path_clone = path.clone();
    let handle = app_handle.clone();

    // Start emulation thread
    let thread_handle = thread::spawn(move || {
        run_emulation_loop(
            handle,
            controller_info,
            profile,
            stop_flag_clone,
            path_clone,
            battery_level_clone,
            battery_charging_clone,
        );
    });

    // Store the handle
    {
        let mut sessions = state.emulation_sessions.lock().unwrap();
        sessions.insert(
            path,
            EmulationHandle {
                stop_flag,
                thread_handle: Some(thread_handle),
                battery_level,
                battery_charging,
            },
        );
    }

    Ok(())
}

/// Stop emulation for a controller
#[tauri::command]
fn stop_emulation(state: State<AppState>, path: String) -> Result<(), String> {
    let mut sessions = state.emulation_sessions.lock().unwrap();
    if let Some(handle) = sessions.remove(&path) {
        // Signal the thread to stop
        handle.stop_flag.store(true, Ordering::Relaxed);
        // Wait for thread to finish (optional, with timeout)
        if let Some(thread_handle) = handle.thread_handle {
            let _ = thread_handle.join();
        }
        Ok(())
    } else {
        Err("No emulation running for this controller".to_string())
    }
}

/// Get emulation status for all controllers
#[tauri::command]
fn get_emulation_status(state: State<AppState>) -> Vec<EmulationStatusDto> {
    let sessions = state.emulation_sessions.lock().unwrap();
    sessions
        .iter()
        .map(|(path, handle)| EmulationStatusDto {
            controller_path: path.clone(),
            running: true,
            battery_level: handle.battery_level.load(Ordering::Relaxed),
            battery_charging: handle.battery_charging.load(Ordering::Relaxed),
        })
        .collect()
}

/// The main emulation loop - runs in a background thread
fn run_emulation_loop(
    app_handle: AppHandle,
    controller_info: ControllerInfo,
    profile: Profile,
    stop_flag: Arc<AtomicBool>,
    path: String,
    battery_level: Arc<std::sync::atomic::AtomicU8>,
    battery_charging: Arc<AtomicBool>,
) {
    tracing::info!(
        "Starting emulation for controller: {}",
        controller_info.name
    );

    // Open the HID device
    let mut hid_device = match HidDevice::open(&controller_info) {
        Ok(device) => device,
        Err(e) => {
            tracing::error!("Failed to open HID device: {}", e);
            return;
        }
    };

    // Connect to ViGEm and create virtual Xbox controller
    let vigem_bus = match VigemBus::connect() {
        Ok(bus) => bus,
        Err(e) => {
            tracing::error!("Failed to connect to ViGEmBus: {}", e);
            return;
        }
    };

    let mut virtual_xbox = match vigem_bus.create_xbox360() {
        Ok(xbox) => xbox,
        Err(e) => {
            tracing::error!("Failed to create virtual Xbox controller: {}", e);
            return;
        }
    };

    tracing::info!("Virtual Xbox 360 controller created");

    let mut button_state = ButtonActionState::new();
    let mut frames: u64 = 0;
    let mut errors: u64 = 0;
    let poll_interval = Duration::from_micros(4000); // ~250Hz

    // Main loop
    while !stop_flag.load(Ordering::Relaxed) {
        // Read from HID device
        match hid_device.read_state() {
            Ok(Some(controller_state)) => {
                frames += 1;

                // Update shared battery state for get_emulation_status queries
                battery_level.store(controller_state.battery_level, Ordering::Relaxed);
                battery_charging.store(controller_state.battery_charging, Ordering::Relaxed);

                // Convert to Xbox state using profile button mapping
                let xbox_state = Xbox360State::from_mapped_with_state(
                    &controller_state,
                    &profile.buttons,
                    &mut button_state,
                );

                // Send to virtual Xbox controller
                if let Err(e) = virtual_xbox.update(&xbox_state) {
                    tracing::warn!("Failed to update virtual controller: {}", e);
                    errors += 1;
                }

                // Emit battery status periodically (every ~500 frames = ~2 seconds)
                if frames % 500 == 0 {
                    let _ = app_handle.emit(
                        "emulation-status",
                        EmulationStatusPayload {
                            controller_path: path.clone(),
                            running: true,
                            battery_level: controller_state.battery_level,
                            battery_charging: controller_state.battery_charging,
                            frames_processed: frames,
                            error_count: errors,
                        },
                    );
                }
            }
            Ok(None) => {
                // No data available, sleep a bit
                thread::sleep(Duration::from_micros(500));
            }
            Err(e) => {
                errors += 1;
                if errors % 100 == 0 {
                    tracing::warn!("HID read error: {}", e);
                }
                thread::sleep(Duration::from_millis(10));
            }
        }

        // Small sleep to not spin too fast
        thread::sleep(poll_interval);
    }

    tracing::info!(
        "Emulation stopped for controller: {} (frames: {}, errors: {})",
        controller_info.name,
        frames,
        errors
    );

    // Emit final status
    let _ = app_handle.emit(
        "emulation-status",
        EmulationStatusPayload {
            controller_path: path,
            running: false,
            battery_level: 0,
            battery_charging: false,
            frames_processed: frames,
            error_count: errors,
        },
    );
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

                    // Get custom name if exists
                    let custom_name = {
                        let names = state.controller_names.lock().unwrap();
                        names.get(&info.path).cloned()
                    };

                    // Emit event to frontend
                    let payload = ControllerEventPayload {
                        event_type: "connected".to_string(),
                        controller: ControllerInfoDto::from_info(&info, custom_name),
                    };
                    let _ = handle.emit("controller-change", payload);
                }
                ControllerEvent::Disconnected(info) => {
                    // Update state
                    {
                        let mut controllers = state.controllers.lock().unwrap();
                        controllers.retain(|c| c.path != info.path);
                    }

                    // Get custom name if exists
                    let custom_name = {
                        let names = state.controller_names.lock().unwrap();
                        names.get(&info.path).cloned()
                    };

                    // Emit event to frontend
                    let payload = ControllerEventPayload {
                        event_type: "disconnected".to_string(),
                        controller: ControllerInfoDto::from_info(&info, custom_name),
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
        .setup(|app| {
            // Get config directory for persistent storage
            let config_dir = app
                .path()
                .app_config_dir()
                .unwrap_or_else(|_| PathBuf::from("."));

            // Initialize state with config directory
            app.manage(AppState::new(config_dir));

            let handle = app.handle().clone();
            start_controller_watcher(handle.clone());
            start_vigem_checker(handle);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_status,
            scan_controllers,
            rename_controller,
            get_profiles,
            get_active_profile,
            set_active_profile,
            save_profile,
            delete_profile,
            set_lightbar,
            set_trigger_effect,
            test_rumble,
            start_emulation,
            stop_emulation,
            get_emulation_status,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
