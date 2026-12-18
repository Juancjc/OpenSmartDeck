use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RawDeviceState {
    Device,
    Unauthorized,
    Offline,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawDeviceEntry {
    pub serial: String,
    pub state: RawDeviceState,
    pub is_emulator: bool,
}

/// Parses `adb devices -l` output. Ignores the header line and blank lines.
/// Device state words other than device/unauthorized/offline are ignored
/// (e.g. a device still coming up can show other transient states).
pub fn parse_devices_l(output: &str) -> Vec<RawDeviceEntry> {
    output
        .lines()
        .filter_map(|line| {
            let line = line.trim();
            if line.is_empty() || line.starts_with("List of devices attached") {
                return None;
            }
            let mut parts = line.split_whitespace();
            let serial = parts.next()?.to_string();
            let state = match parts.next()? {
                "device" => RawDeviceState::Device,
                "unauthorized" => RawDeviceState::Unauthorized,
                "offline" => RawDeviceState::Offline,
                _ => return None,
            };
            let is_emulator = serial.starts_with("emulator-");
            Some(RawDeviceEntry { serial, state, is_emulator })
        })
        .collect()
}

/// Parses `adb -s SERIAL shell getprop` output (`[key]: [value]` lines)
/// into a lookup map. Malformed lines are skipped.
pub fn parse_getprop(output: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for line in output.lines() {
        let line = line.trim();
        let Some(rest) = line.strip_prefix('[') else { continue };
        let Some((key, rest)) = rest.split_once(']') else { continue };
        let Some(rest) = rest.trim().strip_prefix(':') else { continue };
        let Some(rest) = rest.trim().strip_prefix('[') else { continue };
        let Some((value, _)) = rest.rsplit_once(']') else { continue };
        map.insert(key.to_string(), value.to_string());
    }
    map
}

/// Parses `adb -s SERIAL shell wm size` ("Physical size: 1080x1920").
/// Returns None if the command isn't supported (common on old API levels).
pub fn parse_wm_size(output: &str) -> Option<(u32, u32)> {
    let line = output.lines().find(|l| l.contains("Physical size:"))?;
    let dims = line.split("Physical size:").nth(1)?.trim();
    let (w, h) = dims.split_once('x')?;
    Some((w.trim().parse().ok()?, h.trim().parse().ok()?))
}

/// Parses `adb -s SERIAL shell wm density` ("Physical density: 160").
pub fn parse_wm_density(output: &str) -> Option<u32> {
    let line = output.lines().find(|l| l.contains("Physical density:"))?;
    let value = line.split("Physical density:").nth(1)?.trim();
    value.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_devices_l_with_mixed_states() {
        let output = "List of devices attached\n\
                       emulator-5554   device product:sdk_gphone64_x86_64 model:sdk_gphone64_x86_64 transport_id:1\n\
                       0A1B2C3D        offline usb:2-1 transport_id:2\n\
                       ZY223JQPWK      unauthorized usb:1-1 transport_id:3\n\
                       \n";
        let devices = parse_devices_l(output);
        assert_eq!(devices.len(), 3);
        assert_eq!(devices[0].serial, "emulator-5554");
        assert_eq!(devices[0].state, RawDeviceState::Device);
        assert!(devices[0].is_emulator);
        assert_eq!(devices[1].state, RawDeviceState::Offline);
        assert!(!devices[1].is_emulator);
        assert_eq!(devices[2].state, RawDeviceState::Unauthorized);
    }

    #[test]
    fn parses_getprop_bracketed_lines() {
        let output = "[ro.product.model]: [sdk_gphone64_x86_64]\n\
                       [ro.build.version.release]: [16]\n\
                       [ro.build.version.sdk]: [36]\n\
                       not a valid line\n";
        let props = parse_getprop(output);
        assert_eq!(props.get("ro.product.model").unwrap(), "sdk_gphone64_x86_64");
        assert_eq!(props.get("ro.build.version.sdk").unwrap(), "36");
        assert_eq!(props.len(), 3);
    }

    #[test]
    fn parses_wm_size_and_density() {
        assert_eq!(parse_wm_size("Physical size: 1024x600\n"), Some((1024, 600)));
        assert_eq!(parse_wm_density("Physical density: 160\n"), Some(160));
    }

    #[test]
    fn wm_commands_return_none_when_unsupported() {
        assert_eq!(parse_wm_size("Error: command not found\n"), None);
        assert_eq!(parse_wm_density(""), None);
    }
}
