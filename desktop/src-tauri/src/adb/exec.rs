use std::path::Path;
use std::process::{Command, Output};

/// Builds the full argument list `-s SERIAL <args...>` that every
/// device-directed adb invocation must use (never the default device).
pub fn build_args(serial: &str, args: &[&str]) -> Vec<String> {
    let mut full = Vec::with_capacity(args.len() + 2);
    full.push("-s".to_string());
    full.push(serial.to_string());
    full.extend(args.iter().map(|a| a.to_string()));
    full
}

/// Runs `adb -s SERIAL <args...>` and returns the raw process output.
/// Not unit-tested directly (requires a real adb + device); exercised by
/// Task 14's emulator integration test. Callers decide success/failure by
/// inspecting `Output::status`/`stdout`/`stderr`.
pub fn run(adb_path: &Path, serial: &str, args: &[&str]) -> std::io::Result<Output> {
    Command::new(adb_path).args(build_args(serial, args)).output()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_args_puts_serial_flag_first() {
        let args = build_args("emulator-5554", &["shell", "getprop"]);
        assert_eq!(args, vec!["-s", "emulator-5554", "shell", "getprop"]);
    }
}
