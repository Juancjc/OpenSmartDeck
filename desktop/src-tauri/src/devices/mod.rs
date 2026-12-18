use crate::adb::{RawDeviceEntry, RawDeviceState};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceState {
    Device,
    Unauthorized,
    Offline,
}

impl From<RawDeviceState> for DeviceState {
    fn from(raw: RawDeviceState) -> Self {
        match raw {
            RawDeviceState::Device => DeviceState::Device,
            RawDeviceState::Unauthorized => DeviceState::Unauthorized,
            RawDeviceState::Offline => DeviceState::Offline,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Device {
    pub serial: String,
    pub state: DeviceState,
    pub is_emulator: bool,
    pub model: Option<String>,
    pub android_version: Option<String>,
    pub api_level: Option<u32>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub density: Option<u32>,
}

impl Device {
    fn new(entry: &RawDeviceEntry) -> Self {
        Device {
            serial: entry.serial.clone(),
            state: entry.state.clone().into(),
            is_emulator: entry.is_emulator,
            model: None,
            android_version: None,
            api_level: None,
            width: None,
            height: None,
            density: None,
        }
    }
}

#[derive(Debug, Default)]
pub struct DeviceRegistry {
    devices: HashMap<String, Device>,
}

impl DeviceRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Reconciles the registry with a fresh `adb devices -l` poll: devices
    /// no longer listed are removed, known devices have only their
    /// state/is_emulator refreshed (enriched metadata is preserved), and
    /// newly seen devices are added with empty metadata.
    pub fn sync(&mut self, entries: Vec<RawDeviceEntry>) {
        let seen: Vec<String> = entries.iter().map(|e| e.serial.clone()).collect();
        self.devices.retain(|serial, _| seen.contains(serial));

        for entry in &entries {
            self.devices
                .entry(entry.serial.clone())
                .and_modify(|d| {
                    d.state = entry.state.clone().into();
                    d.is_emulator = entry.is_emulator;
                })
                .or_insert_with(|| Device::new(entry));
        }
    }

    pub fn get(&self, serial: &str) -> Option<&Device> {
        self.devices.get(serial)
    }

    pub fn list(&self) -> Vec<&Device> {
        self.devices.values().collect()
    }

    /// Merges enrichment data (from `getprop`/`wm`/the device's own `hello`
    /// payload) into an already-known device. No-op if the serial isn't
    /// currently tracked (e.g. it disconnected mid-enrichment).
    pub fn enrich(
        &mut self,
        serial: &str,
        model: Option<String>,
        android_version: Option<String>,
        api_level: Option<u32>,
        width: Option<u32>,
        height: Option<u32>,
        density: Option<u32>,
    ) {
        if let Some(device) = self.devices.get_mut(serial) {
            if model.is_some() {
                device.model = model;
            }
            if android_version.is_some() {
                device.android_version = android_version;
            }
            if api_level.is_some() {
                device.api_level = api_level;
            }
            if width.is_some() {
                device.width = width;
            }
            if height.is_some() {
                device.height = height;
            }
            if density.is_some() {
                device.density = density;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(serial: &str, state: RawDeviceState, is_emulator: bool) -> RawDeviceEntry {
        RawDeviceEntry { serial: serial.to_string(), state, is_emulator }
    }

    #[test]
    fn sync_adds_new_devices() {
        let mut reg = DeviceRegistry::new();
        reg.sync(vec![entry("emulator-5554", RawDeviceState::Device, true)]);
        assert_eq!(reg.list().len(), 1);
        assert_eq!(reg.get("emulator-5554").unwrap().state, DeviceState::Device);
    }

    #[test]
    fn sync_removes_devices_no_longer_listed() {
        let mut reg = DeviceRegistry::new();
        reg.sync(vec![entry("A", RawDeviceState::Device, false)]);
        reg.sync(vec![]);
        assert!(reg.get("A").is_none());
    }

    #[test]
    fn sync_updates_state_transition() {
        let mut reg = DeviceRegistry::new();
        reg.sync(vec![entry("A", RawDeviceState::Offline, false)]);
        reg.sync(vec![entry("A", RawDeviceState::Device, false)]);
        assert_eq!(reg.get("A").unwrap().state, DeviceState::Device);
    }

    #[test]
    fn sync_preserves_enriched_metadata_across_polls() {
        let mut reg = DeviceRegistry::new();
        reg.sync(vec![entry("A", RawDeviceState::Device, false)]);
        reg.enrich("A", Some("Pixel".into()), Some("16".into()), Some(36), Some(1024), Some(600), Some(160));
        reg.sync(vec![entry("A", RawDeviceState::Device, false)]); // another poll, no getprop re-run

        let device = reg.get("A").unwrap();
        assert_eq!(device.model.as_deref(), Some("Pixel"));
        assert_eq!(device.api_level, Some(36));
    }

    #[test]
    fn enrich_is_noop_for_unknown_serial() {
        let mut reg = DeviceRegistry::new();
        reg.enrich("ghost", Some("x".into()), None, None, None, None, None);
        assert!(reg.get("ghost").is_none());
    }
}
