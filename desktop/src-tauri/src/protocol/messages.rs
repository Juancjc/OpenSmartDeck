use serde::{Deserialize, Serialize};

pub const PROTOCOL_VERSION: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Orientation {
    Portrait,
    Landscape,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeviceInfo {
    pub model: String,
    pub android_version: String,
    pub api_level: u32,
    pub width: u32,
    pub height: u32,
    pub density: u32,
    pub orientation: Orientation,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HelloMessage {
    pub protocol_version: u32,
    pub device: DeviceInfo,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConfigMessage {
    pub orientation: Orientation,
    pub refresh_interval_ms: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct SensorsData {
    pub cpu_usage: Option<f64>,
    pub cpu_temperature: Option<f64>,
    pub gpu_usage: Option<f64>,
    pub gpu_temperature: Option<f64>,
    pub ram_usage: Option<f64>,
    pub ram_used_mb: Option<u64>,
    pub ram_total_mb: Option<u64>,
    pub disk_usage: Option<f64>,
    pub network_download_bps: Option<u64>,
    pub network_upload_bps: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SensorsMessage {
    pub timestamp: u64,
    pub data: SensorsData,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum Message {
    #[serde(rename = "hello")]
    Hello(HelloMessage),
    #[serde(rename = "config")]
    Config(ConfigMessage),
    #[serde(rename = "sensors")]
    Sensors(SensorsMessage),
    #[serde(rename = "ping")]
    Ping,
    #[serde(rename = "pong")]
    Pong,
    #[serde(other)]
    Unknown,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    fn fixture(name: &str) -> String {
        let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        path.push("../../protocol/examples");
        path.push(name);
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {:?}: {}", path, e))
    }

    #[test]
    fn parses_hello_fixture() {
        let json = fixture("hello.json");
        let msg: Message = serde_json::from_str(&json).expect("hello.json should parse");
        match msg {
            Message::Hello(h) => {
                assert_eq!(h.protocol_version, 1);
                assert_eq!(h.device.model, "Android Tablet");
                assert_eq!(h.device.api_level, 16);
                assert_eq!(h.device.orientation, Orientation::Landscape);
            }
            other => panic!("expected Hello, got {:?}", other),
        }
    }

    #[test]
    fn parses_config_fixture() {
        let json = fixture("config.json");
        let msg: Message = serde_json::from_str(&json).expect("config.json should parse");
        assert_eq!(
            msg,
            Message::Config(ConfigMessage {
                orientation: Orientation::Landscape,
                refresh_interval_ms: 1000,
            })
        );
    }

    #[test]
    fn parses_sensors_fixture_with_all_values_present() {
        let json = fixture("sensors.json");
        let msg: Message = serde_json::from_str(&json).expect("sensors.json should parse");
        match msg {
            Message::Sensors(s) => {
                assert_eq!(s.timestamp, 1790000000);
                assert_eq!(s.data.cpu_usage, Some(35.2));
                assert_eq!(s.data.ram_used_mb, Some(13926));
            }
            other => panic!("expected Sensors, got {:?}", other),
        }
    }

    #[test]
    fn sensors_data_defaults_missing_fields_to_none() {
        let json = r#"{"type":"sensors","timestamp":1,"data":{"cpu_usage":12.0}}"#;
        let msg: Message = serde_json::from_str(json).expect("partial sensors payload should parse");
        match msg {
            Message::Sensors(s) => {
                assert_eq!(s.data.cpu_usage, Some(12.0));
                assert_eq!(s.data.gpu_usage, None);
                assert_eq!(s.data.ram_used_mb, None);
            }
            other => panic!("expected Sensors, got {:?}", other),
        }
    }

    #[test]
    fn parses_ping_and_pong_fixtures() {
        let ping: Message = serde_json::from_str(&fixture("ping.json")).unwrap();
        let pong: Message = serde_json::from_str(&fixture("pong.json")).unwrap();
        assert_eq!(ping, Message::Ping);
        assert_eq!(pong, Message::Pong);
    }

    #[test]
    fn round_trips_hello_through_serialize_and_deserialize() {
        let original = Message::Hello(HelloMessage {
            protocol_version: PROTOCOL_VERSION,
            device: DeviceInfo {
                model: "Pixel".into(),
                android_version: "9".into(),
                api_level: 28,
                width: 1024,
                height: 600,
                density: 213,
                orientation: Orientation::Portrait,
            },
        });
        let json = serde_json::to_string(&original).unwrap();
        let parsed: Message = serde_json::from_str(&json).unwrap();
        assert_eq!(original, parsed);
    }

    #[test]
    fn unknown_message_type_does_not_fail_parsing() {
        let msg: Message = serde_json::from_str(r#"{"type":"touch_event","x":1,"y":2}"#).unwrap();
        assert_eq!(msg, Message::Unknown);
    }
}
