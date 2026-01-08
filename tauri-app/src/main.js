// DualControl Frontend
// Communicates with the Tauri backend via IPC

// ========== State ==========
let currentProfile = null;
let controllers = [];
let invoke = null;
let listen = null;
// Emulation state per controller path
let emulationState = {}; // { path: { running: bool, battery: number, charging: bool } }

// ========== DOM Elements ==========
let vigemStatus, controllerCount, controllerList, profileSelect;
let scanBtn, saveProfileBtn, newProfileBtn, testRumbleBtn;

// ========== Initialization ==========
async function init() {
  console.log('DualControl UI initializing...');

  // Get Tauri APIs
  invoke = window.__TAURI__.core.invoke;
  listen = window.__TAURI__.event.listen;

  // Get DOM elements
  vigemStatus = document.getElementById('vigem-status');
  controllerCount = document.getElementById('controller-count');
  controllerList = document.getElementById('controller-list');
  profileSelect = document.getElementById('profile-select');
  scanBtn = document.getElementById('scan-btn');
  saveProfileBtn = document.getElementById('save-profile-btn');
  newProfileBtn = document.getElementById('new-profile-btn');
  testRumbleBtn = document.getElementById('test-rumble-btn');

  // Set up event listeners
  setupEventListeners();

  // Subscribe to backend events for automatic updates
  await setupBackendEventListeners();

  // Initial data load
  await refreshStatus();
  await loadProfiles();

  // Do initial scan to catch controllers connected before frontend loaded
  // (backend events may fire before frontend subscribes)
  await scanControllers();

  // Sync emulation state with backend
  await syncEmulationStatus();

  console.log('DualControl UI initialized');
}

// ========== Backend Event Listeners ==========
async function setupBackendEventListeners() {
  // Listen for controller connect/disconnect events
  await listen('controller-change', (event) => {
    console.log('Controller event:', event.payload);
    const { event_type, controller } = event.payload;

    if (event_type === 'connected') {
      // Add controller if not already in list
      if (!controllers.find(c => c.path === controller.path)) {
        controllers.push(controller);
        updateControllerList();
        updateControllerCount();
      }
    } else if (event_type === 'disconnected') {
      // Remove controller from list
      controllers = controllers.filter(c => c.path !== controller.path);
      updateControllerList();
      updateControllerCount();
    }
  });

  // Listen for ViGEm status changes
  await listen('vigem-status', (event) => {
    console.log('ViGEm status event:', event.payload);
    const { available } = event.payload;
    updateVigemStatus(available);
  });

  // Listen for emulation status updates
  await listen('emulation-status', (event) => {
    console.log('Emulation status event:', event.payload);
    const { controller_path, running, battery_level, battery_charging } = event.payload;
    emulationState[controller_path] = {
      running,
      battery: battery_level,
      charging: battery_charging
    };
    updateControllerList();
  });
}

// ========== Event Listeners ==========
function setupEventListeners() {
  // Tabs
  document.querySelectorAll('.tab').forEach(tab => {
    tab.addEventListener('click', () => switchTab(tab.dataset.tab));
  });

  // Scan button (now "Rescan" for manual refresh)
  scanBtn.addEventListener('click', scanControllers);

  // Profile actions
  profileSelect.addEventListener('change', () => loadProfile(profileSelect.value));
  saveProfileBtn.addEventListener('click', saveProfile);
  newProfileBtn.addEventListener('click', createNewProfile);

  // Range sliders - update display values
  document.querySelectorAll('input[type="range"]').forEach(slider => {
    slider.addEventListener('input', () => {
      const display = document.getElementById(slider.id + '-value');
      if (display) {
        const suffix = slider.id.includes('deadzone') ? '%' : '';
        display.textContent = slider.value + suffix;
      }
    });
  });

  // Color picker
  const colorPicker = document.getElementById('lightbar-color');
  if (colorPicker) {
    colorPicker.addEventListener('change', () => setLightbarColor(colorPicker.value));
  }

  // Color presets
  document.querySelectorAll('.color-preset').forEach(preset => {
    preset.addEventListener('click', () => {
      const color = preset.dataset.color;
      document.getElementById('lightbar-color').value = color;
      setLightbarColor(color);
    });
  });

  // Rumble test
  testRumbleBtn.addEventListener('click', testRumble);

  // Trigger effects
  const rightTriggerEffect = document.getElementById('right-trigger-effect');
  const leftTriggerEffect = document.getElementById('left-trigger-effect');
  if (rightTriggerEffect) {
    rightTriggerEffect.addEventListener('change', () => applyTriggerEffect('right'));
  }
  if (leftTriggerEffect) {
    leftTriggerEffect.addEventListener('change', () => applyTriggerEffect('left'));
  }
}

// ========== Tab Navigation ==========
function switchTab(tabName) {
  // Update tab buttons
  document.querySelectorAll('.tab').forEach(tab => {
    tab.classList.toggle('active', tab.dataset.tab === tabName);
  });

  // Update panels
  document.querySelectorAll('.panel').forEach(panel => {
    panel.classList.toggle('active', panel.id === tabName + '-panel');
  });
}

// ========== Status ==========
async function refreshStatus() {
  try {
    const status = await invoke('get_status');
    updateVigemStatus(status.vigem_available);
    controllerCount.textContent = `Controllers: ${status.controller_count}`;
  } catch (error) {
    console.error('Failed to get status:', error);
    vigemStatus.textContent = 'ViGEm: Error';
    vigemStatus.classList.add('error');
    vigemStatus.classList.remove('success');
  }
}

function updateVigemStatus(available) {
  vigemStatus.textContent = available ? 'ViGEm: Ready' : 'ViGEm: Not Available';
  vigemStatus.classList.toggle('success', available);
  vigemStatus.classList.toggle('error', !available);
}

function updateControllerCount() {
  controllerCount.textContent = `Controllers: ${controllers.length}`;
}

// ========== Controllers ==========
async function scanControllers() {
  scanBtn.disabled = true;
  scanBtn.textContent = 'Scanning...';

  try {
    controllers = await invoke('scan_controllers');
    updateControllerList();
    updateControllerCount();
  } catch (error) {
    console.error('Failed to scan controllers:', error);
  } finally {
    scanBtn.disabled = false;
    scanBtn.textContent = 'Rescan';
  }
}

function updateControllerList() {
  if (controllers.length === 0) {
    controllerList.innerHTML = '<p class="empty-state">No controllers detected</p>';
    return;
  }

  controllerList.innerHTML = controllers.map((controller, index) => {
    const displayName = controller.custom_name || controller.controller_type;
    const state = emulationState[controller.path] || { running: false, battery: null, charging: false };
    const isEmulating = state.running;
    const batteryDisplay = (state.battery != null && state.battery !== undefined) ? formatBattery(state.battery, state.charging) : '';

    return `
    <div class="controller-item ${isEmulating ? 'emulating' : ''}" data-index="${index}" data-path="${controller.path}">
      <span class="controller-icon">🎮</span>
      <div class="controller-info">
        <h3 class="controller-name">${displayName}</h3>
        <p>${controller.connection_type}${batteryDisplay}</p>
      </div>
      <div class="controller-actions">
        <button class="emulate-btn ${isEmulating ? 'stop' : 'start'}" title="${isEmulating ? 'Stop emulation' : 'Start emulation'}">
          ${isEmulating ? '⏹' : '▶'}
        </button>
        <button class="rename-btn" title="Rename controller">✏️</button>
      </div>
    </div>
  `;
  }).join('');

  // Add click handlers
  controllerList.querySelectorAll('.controller-item').forEach(item => {
    item.addEventListener('click', (e) => {
      // Don't select if clicking a button
      if (e.target.tagName === 'BUTTON') return;
      document.querySelectorAll('.controller-item').forEach(i => i.classList.remove('active'));
      item.classList.add('active');
    });

    // Emulate button click
    item.querySelector('.emulate-btn').addEventListener('click', (e) => {
      e.stopPropagation();
      const path = item.dataset.path;
      toggleEmulation(path);
    });

    // Rename button click
    item.querySelector('.rename-btn').addEventListener('click', (e) => {
      e.stopPropagation();
      const path = item.dataset.path;
      const controller = controllers.find(c => c.path === path);
      renameController(path, controller);
    });
  });
}

// Format battery display
function formatBattery(level, charging) {
  const icon = charging ? '⚡' : '🔋';
  return ` • ${icon} ${level}%`;
}

// Sync emulation status with backend
async function syncEmulationStatus() {
  try {
    const statuses = await invoke('get_emulation_status');
    // Mark all running emulations and sync battery state
    statuses.forEach(status => {
      emulationState[status.controller_path] = {
        running: status.running,
        battery: status.battery_level,
        charging: status.battery_charging
      };
    });
    updateControllerList();
  } catch (error) {
    console.error('Failed to sync emulation status:', error);
  }
}

// Toggle emulation for a controller
async function toggleEmulation(path) {
  const state = emulationState[path] || { running: false };

  try {
    if (state.running) {
      await invoke('stop_emulation', { path });
      emulationState[path] = { ...state, running: false };
    } else {
      await invoke('start_emulation', { path });
      emulationState[path] = { ...state, running: true };
    }
    updateControllerList();
  } catch (error) {
    console.error('Failed to toggle emulation:', error);
    alert('Emulation error: ' + error);
  }
}

async function renameController(path, controller) {
  const currentName = controller.custom_name || controller.controller_type;
  const newName = prompt('Enter a name for this controller:', currentName);

  if (newName === null) return; // Cancelled

  try {
    await invoke('rename_controller', { path, name: newName.trim() });
    // Update local state
    controller.custom_name = newName.trim() || null;
    updateControllerList();
  } catch (error) {
    console.error('Failed to rename controller:', error);
  }
}

// ========== Profiles ==========
async function loadProfiles() {
  try {
    const profiles = await invoke('get_profiles');

    profileSelect.innerHTML = profiles.map(p =>
      `<option value="${p.name}">${p.name}</option>`
    ).join('');

    // Load active profile
    currentProfile = await invoke('get_active_profile');
    profileSelect.value = currentProfile.name;
    updateUIFromProfile();

  } catch (error) {
    console.error('Failed to load profiles:', error);
  }
}

async function loadProfile(name) {
  try {
    await invoke('set_active_profile', { name });
    currentProfile = await invoke('get_active_profile');
    updateUIFromProfile();
  } catch (error) {
    console.error('Failed to load profile:', error);
  }
}

async function saveProfile() {
  if (!currentProfile) return;

  try {
    updateProfileFromUI();
    await invoke('save_profile', { profile: currentProfile });
    console.log('Profile saved:', currentProfile.name);
  } catch (error) {
    console.error('Failed to save profile:', error);
  }
}

function createNewProfile() {
  const name = prompt('Enter new profile name:');
  if (!name || name.trim() === '') return;

  currentProfile = {
    name: name.trim(),
    description: '',
    buttons: {},
    stick_mapping: {},
    left_stick: {},
    right_stick: {},
    left_trigger: {},
    right_trigger: {},
    leds: {},
    adaptive_triggers: {},
    associated_apps: []
  };

  saveProfile().then(() => loadProfiles());
}

function updateUIFromProfile() {
  if (!currentProfile) return;

  // Update stick settings
  const leftDeadzone = document.getElementById('left-deadzone');
  const rightDeadzone = document.getElementById('right-deadzone');

  if (leftDeadzone && currentProfile.left_stick) {
    leftDeadzone.value = (currentProfile.left_stick.deadzone || 0.1) * 100;
    document.getElementById('left-deadzone-value').textContent = leftDeadzone.value + '%';
  }

  if (rightDeadzone && currentProfile.right_stick) {
    rightDeadzone.value = (currentProfile.right_stick.deadzone || 0.1) * 100;
    document.getElementById('right-deadzone-value').textContent = rightDeadzone.value + '%';
  }

  // Update lightbar color
  if (currentProfile.leds && currentProfile.leds.lightbar) {
    const { red, green, blue } = currentProfile.leds.lightbar;
    const color = '#' + [red, green, blue].map(c => c.toString(16).padStart(2, '0')).join('');
    document.getElementById('lightbar-color').value = color;
  }
}

function updateProfileFromUI() {
  if (!currentProfile) return;

  // Update stick settings
  const leftDeadzone = document.getElementById('left-deadzone');
  const rightDeadzone = document.getElementById('right-deadzone');

  if (leftDeadzone) {
    currentProfile.left_stick = currentProfile.left_stick || {};
    currentProfile.left_stick.deadzone = parseInt(leftDeadzone.value) / 100;
  }

  if (rightDeadzone) {
    currentProfile.right_stick = currentProfile.right_stick || {};
    currentProfile.right_stick.deadzone = parseInt(rightDeadzone.value) / 100;
  }
}

// ========== LED Control ==========
async function setLightbarColor(hexColor) {
  const r = parseInt(hexColor.substr(1, 2), 16);
  const g = parseInt(hexColor.substr(3, 2), 16);
  const b = parseInt(hexColor.substr(5, 2), 16);

  try {
    await invoke('set_lightbar', { red: r, green: g, blue: b });
  } catch (error) {
    console.error('Failed to set lightbar color:', error);
  }
}

// ========== Trigger Effects ==========
async function applyTriggerEffect(trigger) {
  const effectSelect = document.getElementById(trigger + '-trigger-effect');
  const strengthSlider = document.getElementById(trigger + '-trigger-strength');

  const effectType = effectSelect.value;
  const params = {
    position: 2,
    strength: parseInt(strengthSlider.value),
    start: 2,
    end: 5
  };

  try {
    await invoke('set_trigger_effect', { trigger, effectType, params });
  } catch (error) {
    console.error('Failed to set trigger effect:', error);
  }
}

// ========== Haptics ==========
async function testRumble() {
  const left = parseInt(document.getElementById('rumble-left').value);
  const right = parseInt(document.getElementById('rumble-right').value);

  try {
    await invoke('test_rumble', { left, right });
  } catch (error) {
    console.error('Failed to test rumble:', error);
  }
}

// ========== Start ==========
// Wait for Tauri to be ready
window.addEventListener('DOMContentLoaded', () => {
  if (window.__TAURI__ && window.__TAURI__.core) {
    init();
  } else {
    // Fallback for development without Tauri
    console.log('Running in development mode (no Tauri backend)');

    // Get DOM elements
    vigemStatus = document.getElementById('vigem-status');
    controllerCount = document.getElementById('controller-count');

    // Mock status
    vigemStatus.textContent = 'ViGEm: Dev Mode';
    controllerCount.textContent = 'Controllers: 0';
  }
});
