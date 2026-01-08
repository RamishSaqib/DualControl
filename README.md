# DualControl

A Windows application for using PlayStation controllers (DualShock 4 and DualSense) as Xbox 360 controllers. Built with Rust and Tauri.

## Features

- **Xbox 360 Emulation** - Use your PlayStation controller in any game that supports Xbox controllers
- **DualShock 4 Support** - Works with DS4 controllers via USB and Bluetooth
- **DualSense Support** - Works with PS5 DualSense controllers via USB and Bluetooth
- **Battery Display** - See your controller's battery level in real-time
- **Automatic Detection** - Controllers are detected automatically when connected
- **Modern UI** - Clean, dark-themed interface

## Requirements

### ViGEmBus Driver (Required)

DualControl uses ViGEmBus to create virtual Xbox 360 controllers. You must install this driver before using the application.

**Download:** [ViGEmBus Latest Release](https://github.com/nefarius/ViGEmBus/releases/latest)

1. Download `ViGEmBus_Setup_x64.msi` from the releases page
2. Run the installer
3. Restart your computer if prompted

## Installation

### Option 1: Download Installer (Recommended)

1. Go to the [Releases](https://github.com/RamishSaqib/DualControl/releases) page
2. Download `DualControl_x64-setup.exe` (NSIS installer) or `DualControl_x64_en-US.msi` (MSI installer)
3. Run the installer
4. Launch DualControl from the Start Menu

### Option 2: Build from Source

#### Prerequisites

- [Rust](https://rustup.rs/) (latest stable)
- [Node.js](https://nodejs.org/) (v18 or later)
- [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with C++ workload

#### Build Steps

```bash
# Clone the repository
git clone https://github.com/RamishSaqib/DualControl.git
cd DualControl

# Install frontend dependencies
cd tauri-app
npm install

# Build the application
npm run tauri build
```

The built installers will be in `target/release/bundle/`.

## Usage

1. **Install ViGEmBus** if you haven't already (see Requirements above)
2. **Connect your PlayStation controller** via USB or Bluetooth
3. **Launch DualControl**
4. Your controller should appear in the list automatically
5. Click the **Play button** (▶) next to your controller to start Xbox 360 emulation
6. Click the **Stop button** (⏹) to stop emulation

### Status Indicators

- **ViGEm: Ready** (green) - ViGEmBus driver is installed and working
- **ViGEm: Not Available** (red) - ViGEmBus driver is not installed
- **Green border** on controller - Emulation is active
- **Battery icon** - Shows current battery level (Bluetooth only)

## Troubleshooting

### "ViGEm: Not Available"
- Make sure you've installed the ViGEmBus driver
- Try restarting your computer after installation

### Controller not detected
- Try disconnecting and reconnecting the controller
- Click the "Rescan" button
- Make sure no other controller software (DS4Windows, etc.) is running

### Emulation not working in games
- Some games need to be restarted after starting emulation
- Try starting emulation before launching the game

## License

MIT License - see [LICENSE](LICENSE) for details.

## Acknowledgments

- [ViGEmBus](https://github.com/nefarius/ViGEmBus) - Virtual gamepad driver
- [Tauri](https://tauri.app/) - Desktop application framework
- [hidapi](https://github.com/libusb/hidapi) - HID device access
