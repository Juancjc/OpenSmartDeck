pub mod adb;
pub mod devices;
pub mod transport;
pub mod install;
pub mod protocol;

fn protocol_version() -> u32 {
    protocol::PROTOCOL_VERSION
}

#[tauri::command]
fn get_protocol_version() -> u32 {
    protocol_version()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![get_protocol_version])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod lib_tests {
    use super::*;

    #[test]
    fn protocol_version_matches_module_constant() {
        assert_eq!(protocol_version(), protocol::PROTOCOL_VERSION);
    }
}
