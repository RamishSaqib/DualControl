//! Controller watcher for automatic detection of connect/disconnect events

use super::{compare_controller_lists, enumerate_controllers, ControllerInfo};
use std::time::Duration;
use tokio::sync::mpsc;
use tokio::time::interval;

/// Events emitted by the controller watcher
#[derive(Debug, Clone)]
pub enum ControllerEvent {
    /// A controller was connected
    Connected(ControllerInfo),
    /// A controller was disconnected
    Disconnected(ControllerInfo),
    /// An error occurred during enumeration
    Error(String),
}

/// Configuration for the controller watcher
#[derive(Debug, Clone)]
pub struct WatcherConfig {
    /// How often to poll for controller changes (in milliseconds)
    pub poll_interval_ms: u64,
    /// Whether to emit Connected events for initially connected controllers
    pub emit_initial_state: bool,
}

impl Default for WatcherConfig {
    fn default() -> Self {
        Self {
            poll_interval_ms: 1000,
            emit_initial_state: true,
        }
    }
}

/// Watches for controller connect/disconnect events
pub struct ControllerWatcher {
    config: WatcherConfig,
    event_tx: mpsc::Sender<ControllerEvent>,
}

impl ControllerWatcher {
    /// Create a new controller watcher
    pub fn new(config: WatcherConfig) -> (Self, mpsc::Receiver<ControllerEvent>) {
        let (event_tx, event_rx) = mpsc::channel(32);
        (Self { config, event_tx }, event_rx)
    }

    /// Start watching for controller changes
    /// This runs until the receiver is dropped or an unrecoverable error occurs
    pub async fn watch(&self) {
        let mut previous_controllers: Vec<ControllerInfo> = Vec::new();
        let mut poll_interval = interval(Duration::from_millis(self.config.poll_interval_ms));
        let mut first_poll = true;

        loop {
            poll_interval.tick().await;

            // Enumerate current controllers
            let current_controllers = match enumerate_controllers() {
                Ok(controllers) => controllers,
                Err(e) => {
                    // Send error event but continue polling
                    let _ = self
                        .event_tx
                        .send(ControllerEvent::Error(e.to_string()))
                        .await;
                    continue;
                }
            };

            // On first poll, optionally emit initial state
            if first_poll {
                first_poll = false;
                if self.config.emit_initial_state {
                    for controller in &current_controllers {
                        if self
                            .event_tx
                            .send(ControllerEvent::Connected(controller.clone()))
                            .await
                            .is_err()
                        {
                            // Receiver dropped, stop watching
                            return;
                        }
                    }
                }
                previous_controllers = current_controllers;
                continue;
            }

            // Compare with previous list
            let (added, removed) =
                compare_controller_lists(&previous_controllers, &current_controllers);

            // Emit events for changes
            for controller in removed {
                if self
                    .event_tx
                    .send(ControllerEvent::Disconnected(controller))
                    .await
                    .is_err()
                {
                    // Receiver dropped, stop watching
                    return;
                }
            }

            for controller in added {
                if self
                    .event_tx
                    .send(ControllerEvent::Connected(controller))
                    .await
                    .is_err()
                {
                    // Receiver dropped, stop watching
                    return;
                }
            }

            previous_controllers = current_controllers;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hid::{product_ids, ConnectionType, ControllerType, SONY_VENDOR_ID};
    use std::time::Duration;
    use tokio::time::timeout;

    fn make_test_controller(path: &str, controller_type: ControllerType) -> ControllerInfo {
        ControllerInfo {
            path: path.to_string(),
            name: format!("{:?}", controller_type),
            controller_type,
            connection: ConnectionType::Usb,
            vendor_id: SONY_VENDOR_ID,
            product_id: product_ids::DUALSENSE,
        }
    }

    #[test]
    fn test_watcher_config_default_poll_interval() {
        // Given the default config
        let config = WatcherConfig::default();

        // Then the poll interval should be 1000ms
        assert_eq!(config.poll_interval_ms, 1000);
    }

    #[test]
    fn test_controller_event_connected_contains_info() {
        // Given a controller info
        let info = make_test_controller("/dev/hid0", ControllerType::DualSense);

        // When we create a Connected event
        let event = ControllerEvent::Connected(info.clone());

        // Then we can extract the controller info
        if let ControllerEvent::Connected(extracted) = event {
            assert_eq!(extracted.path, "/dev/hid0");
        } else {
            panic!("Expected Connected event");
        }
    }

    #[test]
    fn test_controller_event_disconnected_contains_info() {
        // Given a controller info
        let info = make_test_controller("/dev/hid0", ControllerType::DualShock4);

        // When we create a Disconnected event
        let event = ControllerEvent::Disconnected(info.clone());

        // Then we can extract the controller info
        if let ControllerEvent::Disconnected(extracted) = event {
            assert_eq!(extracted.path, "/dev/hid0");
            assert_eq!(extracted.controller_type, ControllerType::DualShock4);
        } else {
            panic!("Expected Disconnected event");
        }
    }

    #[tokio::test]
    async fn test_watcher_creates_event_channel() {
        // Given a watcher config
        let config = WatcherConfig::default();

        // When we create a watcher
        let (watcher, mut rx) = ControllerWatcher::new(config);

        // Then we should have a working channel
        // Send an event through the internal sender
        let _ = watcher
            .event_tx
            .send(ControllerEvent::Connected(make_test_controller(
                "/dev/hid0",
                ControllerType::DualSense,
            )))
            .await;

        // And receive it
        let event = timeout(Duration::from_millis(100), rx.recv()).await;
        assert!(event.is_ok());
        assert!(event.unwrap().is_some());
    }
}
