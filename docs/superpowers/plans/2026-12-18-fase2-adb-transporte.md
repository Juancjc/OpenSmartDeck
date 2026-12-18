# OpenSmartDeck — Fase 2 (ADB, Instalação, Transporte) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Make the desktop app find a real Android device/emulator over ADB, install/update the OpenSmartDeck APK on it, open a resilient NDJSON TCP connection to it through `adb forward`, and prove the whole chain works end-to-end against a real emulator — so Fase 3 (real sensors) has a connection to carry its data over.

**Architecture:** Five new Rust modules under `desktop/src-tauri/src/` (`adb`, `devices`, `transport`, `install`, `commands`), each with one responsibility and pure, dependency-injected logic wherever the plan can make it so (so tests don't need a real device). The only genuinely untestable-without-hardware code (live TCP sockets, live `adb` process calls) is kept to thin wrappers around the tested pure logic, and is exercised for real in Task 14's emulator integration test. On the Android side, a `TcpServerThread` binds the fixed device-side port, parses NDJSON with Fase 1's `MessageParser`, and answers `ping`/`hello`; `MainActivity` shows a trivial connected/disconnected indicator (the real dashboard is a later phase).

**Tech Stack:** Rust + Tokio (async TCP, timers) + Serde (already present) + `adb`/`aapt` (Android SDK platform-tools / build-tools, invoked as subprocesses) + Tauri 2 commands/events + Vue 3 (thin device-list UI) + Java (Android `TcpServerThread`, `java.net.ServerSocket`).

## Progress (paused 2026-12-18)

Executing via superpowers:subagent-driven-development on worktree branch
`worktree-fase2-adb-transporte` (`.claude/worktrees/fase2-adb-transporte`).

- **Tasks 1–7: done, each individually reviewed and approved** (commits
  `145223c`..`e169608`). `cargo test` was green after every one.
- **Task 8: code committed (`2477282`, "feat: add APK version comparison
  and install-error classification"), but NOT YET REVIEWED** — work was
  paused right after the implementer finished, before the task-reviewer
  subagent was dispatched. **Resume here**: generate the review package
  (`review-package e169608 2477282`) and dispatch the Task 8 reviewer
  before moving on. The implementer reported 6 tests passing (not the
  8 the brief's "Expected" line states — that line undercounts, same
  class of harmless plan-documentation slip as Task 2's; verify the
  actual diff's test count during review rather than treating 6≠8 as a
  defect on its face).
- **Tasks 9–14: not started.**
- Nothing pushed to `origin` yet for this branch — only `master` (through
  the Fase 1 merge plus this plan's own doc commit) is pushed.

Checkboxes below are updated to reflect this: Tasks 1–8's steps are
checked off; Tasks 9–14 are not.

## Global Constraints

- Protocolo: NDJSON (1 JSON por linha, `\n`), já definido em `protocol/schemas/*.json` (Fase 1) — não alterar o protocolo nesta fase, só transportá-lo.
- Porta TCP: base `18765`, incrementando por dispositivo conectado simultaneamente no lado desktop (host port `18765`, `18766`, ...); o lado Android sempre escuta na porta fixa `18765` (é o `adb forward` que mapeia host→device).
- Limite de mensagem: 64 KB. Mensagens maiores são descartadas e logadas; o socket não é encerrado por isso.
- Heartbeat `ping`/`pong` a cada 5s (padrão); 2 ciclos perdidos (10s sem `pong`) ⇒ conexão considerada morta.
- Reconexão com backoff exponencial 1s, 2s, 5s, cap 10s; sempre refazendo `adb forward` (idempotente) antes de reconectar o socket.
- Nenhuma operação de rede/ADB roda na UI thread (nem Rust/Tauri, nem Android) — toda I/O em tasks Tokio (Rust) ou em thread dedicada (Android), nunca bloqueando a main/UI thread.
- Resolução do binário `adb`: PATH → `%ANDROID_HOME%/platform-tools` → `resources/adb/` vendorizado. Todos os comandos usam `-s SERIAL` explicitamente, nunca o dispositivo default.
- `resources/adb/` **não** é vendorizado nesta fase (decisão explícita) — a cascata de resolução deve funcionar e ser testável mesmo sem um binário ali; só PATH/`ANDROID_HOME` são usados de fato nesta máquina.
- Android: Java puro, `minSdkVersion 16`, `targetSdkVersion 28`, `compileSdkVersion 35`, `org.json`, sem AndroidX/Kotlin/Compose (constraints da Fase 1 continuam valendo).
- `ServerSocket` Android faz bind em `127.0.0.1` — nunca em `0.0.0.0`.
- Toda mensagem recebida (nos dois lados) é validada pelo parser tipado; mensagens inválidas/desconhecidas são logadas e descartadas, nunca derrubam a conexão.
- Toda ferramenta Android (Gradle/AGP) deve rodar com `JAVA_HOME` apontando para o Eclipse Adoptium JDK 17 (`C:\Program Files\Eclipse Adoptium\jdk-17.0.18.8-hotspot`), **não** o JBR do Android Studio (que nesta máquina é Java 25, incompatível com Gradle 8.13 — descoberto na Fase 1) e **não** o Java 8 do sistema.
- AVD de teste: `OpenSmartDeck_Tablet7`, 1024×600, densidade 160 (mesma densidade do fixture `protocol/examples/hello.json` da Fase 1), imagem `system-images;android-36;google_apis;x86_64` (única disponível nesta máquina).
- Empacotamento do APK: compilado via Gradle (`assembleDebug`, já funcional desde a Fase 1), copiado manualmente para `resources/apk/opensmartdeck.apk`, embutido como resource estático do Tauri — não recompilado a cada alteração de configuração.
- Commits frequentes, um por task concluída.

---

### Task 1: ADB module — binary resolution

**Files:**
- Create: `desktop/src-tauri/src/adb/mod.rs`
- Create: `desktop/src-tauri/src/adb/resolve.rs`
- Modify: `desktop/src-tauri/src/lib.rs:1` (add `pub mod adb;` below `pub mod protocol;`)
- Modify: `desktop/src-tauri/Cargo.toml` (add `tempfile = "3"` under `[dev-dependencies]`)

**Interfaces:**
- Consumes: nothing from earlier Fase 2 work (first task).
- Produces: `adb::resolve::resolve_adb(path_var: Option<&str>, android_home: Option<&str>, vendored_dir: &Path) -> Option<PathBuf>` and the lower-level `adb::resolve::find_executable(dirs: impl Iterator<Item = PathBuf>, names: &[&str]) -> Option<PathBuf>`. Task 9 (install) and Task 10 (commands wiring) call `resolve_adb` with real `std::env::var("PATH")` / `std::env::var("ANDROID_HOME")` and the app's `resources/adb` dir.

- [x] **Step 1: Add the dev-dependency**

In `desktop/src-tauri/Cargo.toml`, add a new section after `[dependencies]`:

```toml
[dev-dependencies]
tempfile = "3"
```

- [x] **Step 2: Write `resolve.rs` with its tests**

`desktop/src-tauri/src/adb/resolve.rs`:

```rust
use std::path::{Path, PathBuf};

/// Searches each directory in order for a file matching any of `names`.
/// Returns the first match found (first directory wins, then first name).
pub fn find_executable(dirs: impl Iterator<Item = PathBuf>, names: &[&str]) -> Option<PathBuf> {
    for dir in dirs {
        for name in names {
            let candidate = dir.join(name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

fn adb_names() -> &'static [&'static str] {
    &["adb.exe", "adb"]
}

/// Resolution order: PATH -> $ANDROID_HOME/platform-tools -> vendored_dir.
/// Each argument is injected (not read from the real environment) so this
/// function is fully unit-testable; callers pass real env values.
pub fn resolve_adb(path_var: Option<&str>, android_home: Option<&str>, vendored_dir: &Path) -> Option<PathBuf> {
    if let Some(path_var) = path_var {
        let path_dirs = std::env::split_paths(path_var);
        if let Some(found) = find_executable(path_dirs, adb_names()) {
            return Some(found);
        }
    }

    if let Some(home) = android_home {
        let platform_tools = PathBuf::from(home).join("platform-tools");
        if let Some(found) = find_executable(std::iter::once(platform_tools), adb_names()) {
            return Some(found);
        }
    }

    find_executable(std::iter::once(vendored_dir.to_path_buf()), adb_names())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    fn make_fake_adb(dir: &Path) -> PathBuf {
        let path = dir.join("adb.exe");
        fs::write(&path, b"fake").unwrap();
        path
    }

    #[test]
    fn finds_adb_on_path_first() {
        let path_dir = tempdir().unwrap();
        let home_dir = tempdir().unwrap();
        make_fake_adb(path_dir.path());
        fs::create_dir_all(home_dir.path().join("platform-tools")).unwrap();
        make_fake_adb(&home_dir.path().join("platform-tools"));

        let path_var = path_dir.path().to_string_lossy().to_string();
        let home_var = home_dir.path().to_string_lossy().to_string();
        let vendored = tempdir().unwrap();

        let found = resolve_adb(Some(&path_var), Some(&home_var), vendored.path()).unwrap();
        assert_eq!(found, path_dir.path().join("adb.exe"));
    }

    #[test]
    fn falls_back_to_android_home_when_not_on_path() {
        let path_dir = tempdir().unwrap(); // empty, no adb here
        let home_dir = tempdir().unwrap();
        fs::create_dir_all(home_dir.path().join("platform-tools")).unwrap();
        make_fake_adb(&home_dir.path().join("platform-tools"));

        let path_var = path_dir.path().to_string_lossy().to_string();
        let home_var = home_dir.path().to_string_lossy().to_string();
        let vendored = tempdir().unwrap();

        let found = resolve_adb(Some(&path_var), Some(&home_var), vendored.path()).unwrap();
        assert_eq!(found, home_dir.path().join("platform-tools").join("adb.exe"));
    }

    #[test]
    fn falls_back_to_vendored_when_path_and_home_empty() {
        let path_dir = tempdir().unwrap();
        let vendored = tempdir().unwrap();
        make_fake_adb(vendored.path());

        let path_var = path_dir.path().to_string_lossy().to_string();

        let found = resolve_adb(Some(&path_var), None, vendored.path()).unwrap();
        assert_eq!(found, vendored.path().join("adb.exe"));
    }

    #[test]
    fn returns_none_when_nowhere_found() {
        let path_dir = tempdir().unwrap();
        let vendored = tempdir().unwrap();
        let path_var = path_dir.path().to_string_lossy().to_string();

        assert!(resolve_adb(Some(&path_var), None, vendored.path()).is_none());
    }
}
```

- [x] **Step 3: Write `mod.rs`**

`desktop/src-tauri/src/adb/mod.rs`:

```rust
mod resolve;

pub use resolve::{find_executable, resolve_adb};
```

- [x] **Step 4: Wire the module into the crate**

In `desktop/src-tauri/src/lib.rs`, change the top of the file from:

```rust
pub mod protocol;
```

to:

```rust
pub mod adb;
pub mod protocol;
```

- [x] **Step 5: Run the tests**

```bash
cd /c/git/OpenSmartDeck/desktop/src-tauri
cargo test adb::
```

Expected: `test result: ok. 4 passed`.

- [x] **Step 6: Commit**

```bash
cd /c/git/OpenSmartDeck
git add desktop/src-tauri/
git commit -m "feat: resolve adb binary via PATH, ANDROID_HOME, then vendored fallback"
```

---

### Task 2: ADB module — command execution + output parsers

**Files:**
- Create: `desktop/src-tauri/src/adb/exec.rs`
- Create: `desktop/src-tauri/src/adb/parse.rs`
- Modify: `desktop/src-tauri/src/adb/mod.rs` (export new submodules)

**Interfaces:**
- Consumes: `adb::resolve_adb` (Task 1) supplies the `adb_path` callers pass to `exec::run`.
- Produces: `adb::exec::run(adb_path: &Path, serial: &str, args: &[&str]) -> std::io::Result<std::process::Output>` (thin subprocess wrapper, exercised for real only in Task 14's integration test) and `adb::exec::build_args(serial: &str, args: &[&str]) -> Vec<String>` (pure, unit-tested). `adb::parse::{parse_devices_l, parse_getprop, parse_wm_size, parse_wm_density}` are consumed by Task 3 (`devices` module).

- [x] **Step 1: Write `exec.rs` with its one pure, testable piece**

`desktop/src-tauri/src/adb/exec.rs`:

```rust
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
```

- [x] **Step 2: Write `parse.rs` with its tests**

`desktop/src-tauri/src/adb/parse.rs`:

```rust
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
```

- [x] **Step 3: Export the new submodules**

`desktop/src-tauri/src/adb/mod.rs`:

```rust
mod exec;
mod parse;
mod resolve;

pub use exec::{build_args, run};
pub use parse::{parse_devices_l, parse_getprop, parse_wm_density, parse_wm_size, RawDeviceEntry, RawDeviceState};
pub use resolve::{find_executable, resolve_adb};
```

- [x] **Step 4: Run the tests**

```bash
cd /c/git/OpenSmartDeck/desktop/src-tauri
cargo test adb::
```

Expected: `test result: ok. 8 passed` (4 from Task 1 + 4 new).

- [x] **Step 5: Commit**

```bash
cd /c/git/OpenSmartDeck
git add desktop/src-tauri/
git commit -m "feat: parse adb devices/getprop/wm output, wrap device-scoped adb exec"
```

---

### Task 3: Devices module — device model + registry

**Files:**
- Create: `desktop/src-tauri/src/devices/mod.rs`
- Modify: `desktop/src-tauri/src/lib.rs` (add `pub mod devices;`)

**Interfaces:**
- Consumes: `adb::{RawDeviceEntry, RawDeviceState}` (Task 2).
- Produces: `devices::{Device, DeviceState, DeviceRegistry}`. `DeviceRegistry::sync(&mut self, entries: Vec<RawDeviceEntry>)` is the merge entry point Task 10 (commands) calls after each `adb devices -l` poll. `Device` fields `model`/`android_version`/`api_level`/`width`/`height`/`density` are all `Option<T>` and are filled in later (by `getprop`/`wm`/the device's own `hello` payload) — `sync` must never clear them just because a given poll didn't re-fetch them.

- [x] **Step 1: Write `devices/mod.rs` with its tests**

```rust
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
```

- [x] **Step 2: Wire the module into the crate**

In `desktop/src-tauri/src/lib.rs`, add `pub mod devices;` below `pub mod adb;`.

- [x] **Step 3: Run the tests**

```bash
cd /c/git/OpenSmartDeck/desktop/src-tauri
cargo test devices::
```

Expected: `test result: ok. 5 passed`.

- [x] **Step 4: Commit**

```bash
cd /c/git/OpenSmartDeck
git add desktop/src-tauri/
git commit -m "feat: add device registry that merges adb polls without losing enrichment"
```

---

### Task 4: Transport module — NDJSON line framing

**Files:**
- Create: `desktop/src-tauri/src/transport/mod.rs`
- Create: `desktop/src-tauri/src/transport/framing.rs`
- Modify: `desktop/src-tauri/src/lib.rs` (add `pub mod transport;`)

**Interfaces:**
- Consumes: nothing new.
- Produces: `transport::framing::{LineFramer, Framed}`. Task 6 (`DeviceConnection`) feeds raw socket bytes into a `LineFramer` and reacts to each `Framed` item.

- [x] **Step 1: Write `framing.rs` with its tests**

```rust
const MAX_MESSAGE_BYTES: usize = 64 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Framed {
    Line(String),
    /// A line exceeded MAX_MESSAGE_BYTES; it was dropped without closing
    /// the connection. `length` is the number of bytes seen before the
    /// terminating `\n` (for logging), not the (unbounded) buffer size.
    Discarded { length: usize },
}

/// Incrementally reassembles `\n`-terminated NDJSON messages out of raw
/// socket reads, whether a message arrives fragmented across multiple
/// reads or multiple messages arrive concatenated in a single read.
pub struct LineFramer {
    buffer: Vec<u8>,
    pending_len: usize,
    overflowing: bool,
}

impl LineFramer {
    pub fn new() -> Self {
        Self { buffer: Vec::new(), pending_len: 0, overflowing: false }
    }

    pub fn feed(&mut self, bytes: &[u8]) -> Vec<Framed> {
        let mut out = Vec::new();
        for &b in bytes {
            if b == b'\n' {
                if self.overflowing {
                    out.push(Framed::Discarded { length: self.pending_len });
                } else {
                    out.push(Framed::Line(String::from_utf8_lossy(&self.buffer).into_owned()));
                }
                self.buffer.clear();
                self.pending_len = 0;
                self.overflowing = false;
                continue;
            }
            self.pending_len += 1;
            if self.pending_len > MAX_MESSAGE_BYTES {
                self.overflowing = true;
                self.buffer.clear();
            } else {
                self.buffer.push(b);
            }
        }
        out
    }
}

impl Default for LineFramer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_feed_with_one_complete_line() {
        let mut framer = LineFramer::new();
        let out = framer.feed(b"{\"type\":\"ping\"}\n");
        assert_eq!(out, vec![Framed::Line("{\"type\":\"ping\"}".to_string())]);
    }

    #[test]
    fn line_fragmented_across_multiple_feeds() {
        let mut framer = LineFramer::new();
        assert_eq!(framer.feed(b"{\"type\":\"pi"), vec![]);
        let out = framer.feed(b"ng\"}\n");
        assert_eq!(out, vec![Framed::Line("{\"type\":\"ping\"}".to_string())]);
    }

    #[test]
    fn multiple_lines_concatenated_in_one_feed() {
        let mut framer = LineFramer::new();
        let out = framer.feed(b"{\"type\":\"ping\"}\n{\"type\":\"pong\"}\n");
        assert_eq!(
            out,
            vec![
                Framed::Line("{\"type\":\"ping\"}".to_string()),
                Framed::Line("{\"type\":\"pong\"}".to_string()),
            ]
        );
    }

    #[test]
    fn oversized_line_is_discarded_without_breaking_subsequent_lines() {
        let mut framer = LineFramer::new();
        let huge = vec![b'x'; MAX_MESSAGE_BYTES + 10];
        let mut input = huge.clone();
        input.push(b'\n');
        input.extend_from_slice(b"{\"type\":\"ping\"}\n");

        let out = framer.feed(&input);
        assert_eq!(
            out,
            vec![
                Framed::Discarded { length: MAX_MESSAGE_BYTES + 10 },
                Framed::Line("{\"type\":\"ping\"}".to_string()),
            ]
        );
    }
}
```

- [x] **Step 2: Write `transport/mod.rs`**

```rust
pub mod framing;

pub use framing::{Framed, LineFramer};
```

- [x] **Step 3: Wire into the crate**

In `desktop/src-tauri/src/lib.rs`, add `pub mod transport;` below `pub mod devices;`.

- [x] **Step 4: Run the tests**

```bash
cd /c/git/OpenSmartDeck/desktop/src-tauri
cargo test transport::
```

Expected: `test result: ok. 4 passed`.

- [x] **Step 5: Commit**

```bash
cd /c/git/OpenSmartDeck
git add desktop/src-tauri/
git commit -m "feat: add NDJSON line framer with 64KB oversized-message handling"
```

---

### Task 5: Transport module — port allocation + backoff schedule

**Files:**
- Create: `desktop/src-tauri/src/transport/ports.rs`
- Create: `desktop/src-tauri/src/transport/backoff.rs`
- Modify: `desktop/src-tauri/src/transport/mod.rs` (export new submodules)

**Interfaces:**
- Consumes: nothing new.
- Produces: `transport::ports::allocate_port(base: u16, used: &std::collections::HashSet<u16>) -> u16` and `transport::backoff::backoff_delays() -> impl Iterator<Item = std::time::Duration>`. Task 10's commands layer calls `allocate_port` once per connecting device; Task 7's reconnect supervisor calls `backoff_delays` inside its reconnect loop.

- [x] **Step 1: Write `ports.rs` with its tests**

```rust
use std::collections::HashSet;

/// Returns the lowest port >= base not already in `used`. Base is 18765
/// per the design (section 3); each concurrently connected device gets
/// base, base+1, base+2, ... on the desktop (host) side.
pub fn allocate_port(base: u16, used: &HashSet<u16>) -> u16 {
    let mut candidate = base;
    while used.contains(&candidate) {
        candidate += 1;
    }
    candidate
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_base_when_nothing_used() {
        assert_eq!(allocate_port(18765, &HashSet::new()), 18765);
    }

    #[test]
    fn skips_used_ports_in_order() {
        let used: HashSet<u16> = [18765, 18766].into_iter().collect();
        assert_eq!(allocate_port(18765, &used), 18767);
    }

    #[test]
    fn fills_gaps_rather_than_always_incrementing_from_base() {
        let used: HashSet<u16> = [18765].into_iter().collect();
        assert_eq!(allocate_port(18765, &used), 18766);
    }
}
```

- [x] **Step 2: Write `backoff.rs` with its tests**

```rust
use std::time::Duration;

/// Reconnect backoff schedule per the design: 1s, 2s, 5s, then capped at
/// 10s forever (so a long-disconnected device keeps retrying, not
/// hammering `adb`/the socket).
pub fn backoff_delays() -> impl Iterator<Item = Duration> {
    let steps = [1u64, 2, 5];
    steps
        .into_iter()
        .chain(std::iter::repeat(10u64))
        .map(Duration::from_secs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_documented_schedule_then_caps_at_ten_seconds() {
        let delays: Vec<Duration> = backoff_delays().take(6).collect();
        assert_eq!(
            delays,
            vec![
                Duration::from_secs(1),
                Duration::from_secs(2),
                Duration::from_secs(5),
                Duration::from_secs(10),
                Duration::from_secs(10),
                Duration::from_secs(10),
            ]
        );
    }
}
```

- [x] **Step 3: Export the new submodules**

`desktop/src-tauri/src/transport/mod.rs`:

```rust
pub mod backoff;
pub mod framing;
pub mod ports;

pub use backoff::backoff_delays;
pub use framing::{Framed, LineFramer};
pub use ports::allocate_port;
```

- [x] **Step 4: Run the tests**

```bash
cd /c/git/OpenSmartDeck/desktop/src-tauri
cargo test transport::
```

Expected: `test result: ok. 8 passed` (4 framing + 3 ports + 1 backoff).

- [x] **Step 5: Commit**

```bash
cd /c/git/OpenSmartDeck
git add desktop/src-tauri/
git commit -m "feat: add per-device port allocation and reconnect backoff schedule"
```

---

### Task 6: Transport module — live device connection (Tokio)

**Files:**
- Modify: `desktop/src-tauri/Cargo.toml` (add `tokio` dependency)
- Create: `desktop/src-tauri/src/transport/connection.rs`
- Modify: `desktop/src-tauri/src/transport/mod.rs` (export `connection`)

**Interfaces:**
- Consumes: `transport::{LineFramer, Framed}` (Task 4), `protocol::Message` (Fase 1), `adb::run` (Task 2).
- Produces: `transport::connection::DeviceConnection` with `DeviceConnection::connect(adb_path: PathBuf, serial: String, host_port: u16) -> std::io::Result<DeviceConnection>`, exposing `inbound: tokio::sync::mpsc::UnboundedReceiver<protocol::Message>` (every message parsed off the wire, including `Pong`) and `outbound: tokio::sync::mpsc::UnboundedSender<protocol::Message>` (messages to send), plus a `last_pong: Arc<std::sync::Mutex<std::time::Instant>>` the heartbeat task (Task 7) reads. This task genuinely needs a live socket, so it has no unit tests of its own — it's exercised by Task 14's emulator integration test.

- [x] **Step 1: Add the Tokio dependency**

In `desktop/src-tauri/Cargo.toml`, change:

```toml
[dependencies]
tauri = { version = "2", features = [] }
tauri-plugin-opener = "2"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
```

to:

```toml
[dependencies]
tauri = { version = "2", features = [] }
tauri-plugin-opener = "2"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
tokio = { version = "1", features = ["rt-multi-thread", "net", "io-util", "time", "sync", "macros"] }
```

- [x] **Step 2: Write `connection.rs`**

```rust
use crate::adb;
use crate::protocol::Message;
use crate::transport::framing::{Framed, LineFramer};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::mpsc;

const DEVICE_PORT: u16 = 18765;
const CONNECT_RETRY_ATTEMPTS: u32 = 10;
const CONNECT_RETRY_DELAY: Duration = Duration::from_millis(500);

pub struct DeviceConnection {
    pub inbound: mpsc::UnboundedReceiver<Message>,
    pub outbound: mpsc::UnboundedSender<Message>,
    pub last_pong: Arc<Mutex<Instant>>,
}

impl DeviceConnection {
    /// Re-issues `adb forward` (idempotent — safe to call again on an
    /// existing forward) then connects to the freshly-forwarded host port,
    /// retrying briefly since the device-side listener may not be up the
    /// instant `am start` returns.
    pub async fn connect(adb_path: PathBuf, serial: String, host_port: u16) -> std::io::Result<Self> {
        let forward_spec = format!("tcp:{host_port}");
        let device_spec = format!("tcp:{DEVICE_PORT}");
        adb::run(&adb_path, &serial, &["forward", &forward_spec, &device_spec])?;

        let mut last_err = None;
        let mut stream = None;
        for _ in 0..CONNECT_RETRY_ATTEMPTS {
            match TcpStream::connect(("127.0.0.1", host_port)).await {
                Ok(s) => {
                    stream = Some(s);
                    break;
                }
                Err(e) => {
                    last_err = Some(e);
                    tokio::time::sleep(CONNECT_RETRY_DELAY).await;
                }
            }
        }
        let stream = match stream {
            Some(s) => s,
            None => return Err(last_err.unwrap()),
        };

        let (mut read_half, mut write_half) = stream.into_split();
        let (inbound_tx, inbound_rx) = mpsc::unbounded_channel::<Message>();
        let (outbound_tx, mut outbound_rx) = mpsc::unbounded_channel::<Message>();
        let last_pong = Arc::new(Mutex::new(Instant::now()));
        let last_pong_writer = last_pong.clone();

        tokio::spawn(async move {
            let mut framer = LineFramer::new();
            let mut buf = [0u8; 4096];
            loop {
                match read_half.read(&mut buf).await {
                    Ok(0) | Err(_) => break, // connection closed/broken; reconnect supervisor handles it
                    Ok(n) => {
                        for framed in framer.feed(&buf[..n]) {
                            match framed {
                                Framed::Line(line) => match serde_json::from_str::<Message>(&line) {
                                    Ok(msg) => {
                                        if matches!(msg, Message::Pong) {
                                            // Update heartbeat liveness AND forward it on
                                            // `inbound` — the supervisor (Task 7) filters
                                            // Ping/Pong back out before anything reaches the
                                            // app layer, but surfacing it here lets lower-level
                                            // callers (e.g. Task 14's integration test) observe
                                            // the heartbeat exchange directly.
                                            *last_pong_writer.lock().unwrap() = Instant::now();
                                        }
                                        if inbound_tx.send(msg).is_err() {
                                            return; // receiver dropped; stop reading
                                        }
                                    }
                                    Err(e) => {
                                        eprintln!("transport: discarding unparseable line: {e}");
                                    }
                                },
                                Framed::Discarded { length } => {
                                    eprintln!("transport: discarded oversized message ({length} bytes)");
                                }
                            }
                        }
                    }
                }
            }
        });

        tokio::spawn(async move {
            while let Some(msg) = outbound_rx.recv().await {
                let Ok(mut json) = serde_json::to_string(&msg) else { continue };
                json.push('\n');
                if write_half.write_all(json.as_bytes()).await.is_err() {
                    return; // connection broken; reconnect supervisor handles it
                }
            }
        });

        Ok(DeviceConnection { inbound: inbound_rx, outbound: outbound_tx, last_pong })
    }
}
```

- [x] **Step 3: Export the new submodule**

`desktop/src-tauri/src/transport/mod.rs`:

```rust
pub mod backoff;
pub mod connection;
pub mod framing;
pub mod ports;

pub use backoff::backoff_delays;
pub use connection::DeviceConnection;
pub use framing::{Framed, LineFramer};
pub use ports::allocate_port;
```

- [x] **Step 4: Verify the crate compiles**

```bash
cd /c/git/OpenSmartDeck/desktop/src-tauri
cargo build
```

Expected: `Finished` with no errors (no new unit tests in this step — `DeviceConnection::connect` needs a live device, covered by Task 14).

- [x] **Step 5: Commit**

```bash
cd /c/git/OpenSmartDeck
git add desktop/src-tauri/
git commit -m "feat: add Tokio-based device TCP connection over adb forward"
```

---

### Task 7: Transport module — heartbeat + reconnect supervisor

**Files:**
- Create: `desktop/src-tauri/src/transport/supervisor.rs`
- Modify: `desktop/src-tauri/src/transport/mod.rs` (export `supervisor`)

**Interfaces:**
- Consumes: `transport::{DeviceConnection, backoff_delays}` (Task 6, Task 5), `protocol::Message` (Fase 1).
- Produces: `transport::supervisor::supervise_device(adb_path: PathBuf, serial: String, host_port: u16, inbound_tx: tokio::sync::mpsc::UnboundedSender<protocol::Message>, cancel: Arc<std::sync::atomic::AtomicBool>)` — a long-running async task (spawned by Task 10's commands layer) that owns one device's connection lifecycle: connect, heartbeat, detect death, reconnect with backoff, forever until `cancel` is set. It also filters `Ping`/`Pong` out of what it forwards on `inbound_tx`, so callers above this layer (the commands/UI layer) only ever see `Hello`/`Config`/`Sensors`. This is the orchestration layer; its own logic (when to consider a connection dead) is unit-tested via a small pure helper, the rest is integration-tested in Task 14.

- [x] **Step 1: Write `supervisor.rs`**

```rust
use crate::protocol::Message;
use crate::transport::backoff::backoff_delays;
use crate::transport::connection::DeviceConnection;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::mpsc;

const HEARTBEAT_INTERVAL: Duration = Duration::from_secs(5);
const DEAD_AFTER: Duration = Duration::from_secs(10); // 2 missed heartbeats

/// Pure decision: is the connection dead given how long it's been since
/// the last pong? Separated from the async loop so it's unit-testable.
pub fn is_dead(last_pong: Instant, now: Instant) -> bool {
    now.duration_since(last_pong) > DEAD_AFTER
}

/// Owns one device's connection for the lifetime of the app (or until
/// `cancel` is set): connects, sends periodic pings, watches for the
/// connection going dead, and reconnects with backoff — re-running `adb
/// forward` each time, since it's idempotent and the device may have
/// re-paired on a new USB session.
pub async fn supervise_device(
    adb_path: PathBuf,
    serial: String,
    host_port: u16,
    inbound_tx: mpsc::UnboundedSender<Message>,
    cancel: Arc<AtomicBool>,
) {
    let mut backoff = backoff_delays();

    while !cancel.load(Ordering::Relaxed) {
        let connection = match DeviceConnection::connect(adb_path.clone(), serial.clone(), host_port).await {
            Ok(c) => c,
            Err(e) => {
                eprintln!("transport[{serial}]: connect failed: {e}");
                tokio::time::sleep(backoff.next().unwrap()).await;
                continue;
            }
        };
        backoff = backoff_delays(); // reset after a successful connect

        let DeviceConnection { mut inbound, outbound, last_pong } = connection;
        let mut heartbeat = tokio::time::interval(HEARTBEAT_INTERVAL);

        loop {
            if cancel.load(Ordering::Relaxed) {
                return;
            }
            tokio::select! {
                _ = heartbeat.tick() => {
                    if outbound.send(Message::Ping).is_err() {
                        break; // write side died; fall through to reconnect
                    }
                    let last = *last_pong.lock().unwrap();
                    if is_dead(last, Instant::now()) {
                        eprintln!("transport[{serial}]: heartbeat timeout, reconnecting");
                        break;
                    }
                }
                maybe_msg = inbound.recv() => {
                    match maybe_msg {
                        // Ping/Pong are transport plumbing (DeviceConnection
                        // already used Pong to update last_pong above); the
                        // app layer only cares about Hello/Config/Sensors.
                        Some(Message::Ping) | Some(Message::Pong) => {}
                        Some(msg) => {
                            if inbound_tx.send(msg).is_err() {
                                return; // app shutting down
                            }
                        }
                        None => break, // read task ended; connection broken
                    }
                }
            }
        }
        // Connection ended (break above); adb::run("forward", ...) will be
        // re-issued by the next DeviceConnection::connect call before the
        // loop retries, per the idempotent-forward constraint.
        if !cancel.load(Ordering::Relaxed) {
            tokio::time::sleep(backoff.next().unwrap()).await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alive_right_after_a_pong() {
        let now = Instant::now();
        assert!(!is_dead(now, now));
    }

    #[test]
    fn dead_after_two_missed_heartbeats() {
        let last_pong = Instant::now() - Duration::from_secs(11);
        assert!(is_dead(last_pong, Instant::now()));
    }

    #[test]
    fn alive_within_the_grace_window() {
        let last_pong = Instant::now() - Duration::from_secs(9);
        assert!(!is_dead(last_pong, Instant::now()));
    }
}
```

- [x] **Step 2: Export the new submodule**

`desktop/src-tauri/src/transport/mod.rs`:

```rust
pub mod backoff;
pub mod connection;
pub mod framing;
pub mod ports;
pub mod supervisor;

pub use backoff::backoff_delays;
pub use connection::DeviceConnection;
pub use framing::{Framed, LineFramer};
pub use ports::allocate_port;
pub use supervisor::supervise_device;
```

- [x] **Step 3: Run the tests**

```bash
cd /c/git/OpenSmartDeck/desktop/src-tauri
cargo test transport::
```

Expected: `test result: ok. 11 passed` (8 from Tasks 4–5 + 3 new `is_dead` tests).

- [x] **Step 4: Commit**

```bash
cd /c/git/OpenSmartDeck
git add desktop/src-tauri/
git commit -m "feat: add heartbeat-driven reconnect supervisor for device connections"
```

---

### Task 8: Install module — version comparison + error mapping (pure logic)

**Files:**
- Create: `desktop/src-tauri/src/install/mod.rs`
- Create: `desktop/src-tauri/src/install/version.rs`
- Create: `desktop/src-tauri/src/install/error.rs`
- Modify: `desktop/src-tauri/src/lib.rs` (add `pub mod install;`)

**Interfaces:**
- Consumes: nothing new (pure string-parsing logic).
- Produces: `install::version::{apk_version_code_from_badging, installed_version_code_from_dumpsys, InstallAction, decide_action}` and `install::error::{InstallErrorKind, map_install_error}`. Task 9 calls all four when wiring the real `aapt`/`adb install` subprocess calls.

- [x] **Step 1: Write `version.rs` with its tests**

```rust
/// Parses `aapt dump badging <apk>` output for the `versionCode='N'` field
/// on the `package:` line.
pub fn apk_version_code_from_badging(output: &str) -> Option<u32> {
    let line = output.lines().find(|l| l.starts_with("package:"))?;
    let after = line.split("versionCode='").nth(1)?;
    let (code, _) = after.split_once('\'')?;
    code.parse().ok()
}

/// Parses `adb -s SERIAL shell dumpsys package <package>` output for the
/// `versionCode=N` field. Returns None if the package isn't installed
/// (dumpsys prints nothing useful / an empty section for an unknown pkg).
pub fn installed_version_code_from_dumpsys(output: &str) -> Option<u32> {
    let line = output.lines().find(|l| l.trim_start().starts_with("versionCode="))?;
    let after = line.trim_start().strip_prefix("versionCode=")?;
    let code = after.split_whitespace().next()?;
    code.parse().ok()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallAction {
    Install,
    Update,
    Skip,
}

/// Decides what to do given the installed versionCode (None = not
/// installed) and the bundled APK's versionCode.
pub fn decide_action(installed: Option<u32>, bundled: u32) -> InstallAction {
    match installed {
        None => InstallAction::Install,
        Some(v) if v == bundled => InstallAction::Skip,
        Some(_) => InstallAction::Update,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_version_code_from_aapt_badging() {
        let output = "package: name='com.opensmartdeck' versionCode='3' versionName='0.3.0' platformBuildVersionName='16'\n\
                       sdkVersion:'16'\n";
        assert_eq!(apk_version_code_from_badging(output), Some(3));
    }

    #[test]
    fn parses_version_code_from_dumpsys() {
        let output = "Packages:\n  Package [com.opensmartdeck] (abc123):\n    versionCode=2 minSdk=16 targetSdk=28\n    versionName=0.2.0\n";
        assert_eq!(installed_version_code_from_dumpsys(output), Some(2));
    }

    #[test]
    fn dumpsys_of_unknown_package_yields_none() {
        assert_eq!(installed_version_code_from_dumpsys("Unable to find package: com.opensmartdeck\n"), None);
    }

    #[test]
    fn decide_action_table() {
        assert_eq!(decide_action(None, 3), InstallAction::Install);
        assert_eq!(decide_action(Some(2), 3), InstallAction::Update);
        assert_eq!(decide_action(Some(3), 3), InstallAction::Skip);
    }
}
```

- [x] **Step 2: Write `error.rs` with its tests**

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InstallErrorKind {
    OlderSdk,
    InsufficientStorage,
    VersionDowngrade,
    Unknown(String),
}

/// Maps `adb install` stderr/stdout to a specific, user-facing error kind
/// instead of a generic failure (per design section 7, step 4).
pub fn map_install_error(output: &str) -> InstallErrorKind {
    if output.contains("INSTALL_FAILED_OLDER_SDK") {
        InstallErrorKind::OlderSdk
    } else if output.contains("INSTALL_FAILED_INSUFFICIENT_STORAGE") {
        InstallErrorKind::InsufficientStorage
    } else if output.contains("INSTALL_FAILED_VERSION_DOWNGRADE") {
        InstallErrorKind::VersionDowngrade
    } else {
        InstallErrorKind::Unknown(output.trim().to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_known_failure_codes() {
        assert_eq!(
            map_install_error("Failure [INSTALL_FAILED_OLDER_SDK]"),
            InstallErrorKind::OlderSdk
        );
        assert_eq!(
            map_install_error("Failure [INSTALL_FAILED_INSUFFICIENT_STORAGE]"),
            InstallErrorKind::InsufficientStorage
        );
        assert_eq!(
            map_install_error("Failure [INSTALL_FAILED_VERSION_DOWNGRADE]"),
            InstallErrorKind::VersionDowngrade
        );
    }

    #[test]
    fn unrecognized_failure_is_unknown_with_raw_text_preserved() {
        let result = map_install_error("Failure [SOMETHING_NEW]");
        assert_eq!(result, InstallErrorKind::Unknown("Failure [SOMETHING_NEW]".to_string()));
    }
}
```

- [x] **Step 3: Write `mod.rs`**

```rust
mod error;
mod version;

pub use error::{map_install_error, InstallErrorKind};
pub use version::{apk_version_code_from_badging, decide_action, installed_version_code_from_dumpsys, InstallAction};
```

- [x] **Step 4: Wire into the crate**

In `desktop/src-tauri/src/lib.rs`, add `pub mod install;` below `pub mod transport;`.

- [x] **Step 5: Run the tests**

```bash
cd /c/git/OpenSmartDeck/desktop/src-tauri
cargo test install::
```

Expected: `test result: ok. 8 passed`.

- [x] **Step 6: Commit**

```bash
cd /c/git/OpenSmartDeck
git add desktop/src-tauri/
git commit -m "feat: add APK version comparison and install-error classification"
```

---

### Task 9: Build + embed the real APK; install module — subprocess wrappers

**Files:**
- Create: `scripts/build-apk.sh`
- Create: `resources/apk/opensmartdeck.apk` (built artifact, committed per design section 3)
- Create: `desktop/src-tauri/src/install/aapt.rs`
- Create: `desktop/src-tauri/src/install/run.rs`
- Modify: `desktop/src-tauri/src/install/mod.rs` (export new submodules)
- Modify: `desktop/src-tauri/tauri.conf.json` (register `resources/apk/opensmartdeck.apk` as a bundled resource)

**Interfaces:**
- Consumes: `install::{apk_version_code_from_badging, installed_version_code_from_dumpsys, decide_action, map_install_error}` (Task 8), `adb::{run, resolve_adb}` (Tasks 1–2).
- Produces: `install::aapt::locate_aapt(android_home: &Path) -> Option<PathBuf>` (picks the highest installed build-tools version; unit-tested) and `install::run::{install_or_update, launch_app}` (subprocess wrappers; exercised in Task 14). `scripts/build-apk.sh` is the human/CI entry point that (re)generates `resources/apk/opensmartdeck.apk` — this task runs it once to produce the committed artifact.

- [ ] **Step 1: Write `scripts/build-apk.sh`**

```bash
#!/usr/bin/env bash
# Rebuilds the Android debug APK and copies it into resources/apk/, where
# the desktop app's install flow and Tauri's bundler pick it up. Per the
# design, this is run manually during dev, not on every config change.
set -euo pipefail

cd "$(dirname "$0")/.."

JAVA_HOME="/c/Program Files/Eclipse Adoptium/jdk-17.0.18.8-hotspot" \
  ./android/gradlew -p android assembleDebug

cp android/app/build/outputs/apk/debug/app-debug.apk resources/apk/opensmartdeck.apk
echo "Copied $(ls -la resources/apk/opensmartdeck.apk)"
```

- [ ] **Step 2: Run it to produce the committed artifact**

```bash
cd /c/git/OpenSmartDeck
chmod +x scripts/build-apk.sh
./scripts/build-apk.sh
```

Expected: `BUILD SUCCESSFUL`, then `resources/apk/opensmartdeck.apk` exists.

- [ ] **Step 3: Write `aapt.rs` with its tests**

```rust
use std::path::{Path, PathBuf};

/// Finds the highest-versioned `aapt(.exe)` under
/// `$ANDROID_HOME/build-tools/<version>/`. Build-tools version directories
/// sort correctly as plain strings here (e.g. "34.0.0" < "36.1.0") because
/// every segment on this SDK is zero-padded to single digits before the
/// first dot; ties are broken by whichever directory listing visits last
/// for a given prefix, which is acceptable since we only need *a* recent
/// toolchain, not a specific one.
pub fn locate_aapt(android_home: &Path) -> Option<PathBuf> {
    let build_tools_dir = android_home.join("build-tools");
    let mut versions: Vec<String> = std::fs::read_dir(&build_tools_dir)
        .ok()?
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .filter_map(|e| e.file_name().into_string().ok())
        .collect();
    versions.sort();
    let latest = versions.pop()?;
    let candidate_dir = build_tools_dir.join(latest);
    for name in ["aapt.exe", "aapt"] {
        let candidate = candidate_dir.join(name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn picks_highest_version_directory() {
        let home = tempdir().unwrap();
        for version in ["34.0.0", "35.0.0", "36.1.0"] {
            let dir = home.path().join("build-tools").join(version);
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("aapt.exe"), b"fake").unwrap();
        }
        let found = locate_aapt(home.path()).unwrap();
        assert_eq!(found, home.path().join("build-tools").join("36.1.0").join("aapt.exe"));
    }

    #[test]
    fn returns_none_when_no_build_tools_installed() {
        let home = tempdir().unwrap();
        assert!(locate_aapt(home.path()).is_none());
    }
}
```

- [ ] **Step 4: Write `run.rs`**

```rust
use crate::adb;
use crate::install::error::{map_install_error, InstallErrorKind};
use std::path::Path;
use std::process::Command;

const PACKAGE: &str = "com.opensmartdeck";
const ACTIVITY: &str = "com.opensmartdeck/.MainActivity";

/// Runs `adb -s SERIAL install -r <apk>`. `-r` preserves app data across
/// updates since every build shares the same package/signature.
pub fn install_or_update(adb_path: &Path, serial: &str, apk_path: &Path) -> Result<(), InstallErrorKind> {
    let apk_str = apk_path.to_string_lossy();
    let output = adb::run(adb_path, serial, &["install", "-r", &apk_str])
        .map_err(|e| InstallErrorKind::Unknown(e.to_string()))?;
    let combined = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    if output.status.success() && combined.contains("Success") {
        Ok(())
    } else {
        Err(map_install_error(&combined))
    }
}

/// Runs `aapt dump badging <apk>` and returns its stdout for
/// `install::apk_version_code_from_badging` to parse.
pub fn dump_badging(aapt_path: &Path, apk_path: &Path) -> std::io::Result<String> {
    let output = Command::new(aapt_path).args(["dump", "badging"]).arg(apk_path).output()?;
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Runs `adb -s SERIAL shell dumpsys package com.opensmartdeck` and
/// returns its stdout for `install::installed_version_code_from_dumpsys`.
pub fn dump_installed_package(adb_path: &Path, serial: &str) -> std::io::Result<String> {
    let output = adb::run(adb_path, serial, &["shell", "dumpsys", "package", PACKAGE])?;
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Starts the app after a successful install.
pub fn launch_app(adb_path: &Path, serial: &str) -> std::io::Result<()> {
    adb::run(adb_path, serial, &["shell", "am", "start", "-n", ACTIVITY]).map(|_| ())
}
```

- [ ] **Step 5: Export the new submodules**

`desktop/src-tauri/src/install/mod.rs`:

```rust
mod aapt;
mod error;
mod run;
mod version;

pub use aapt::locate_aapt;
pub use error::{map_install_error, InstallErrorKind};
pub use run::{dump_badging, dump_installed_package, install_or_update, launch_app};
pub use version::{apk_version_code_from_badging, decide_action, installed_version_code_from_dumpsys, InstallAction};
```

- [ ] **Step 6: Register the APK as a Tauri bundle resource**

In `desktop/src-tauri/tauri.conf.json`, inside the top-level `"bundle"` object, add:

```json
"resources": ["../../resources/apk/opensmartdeck.apk"]
```

(Path is relative to `desktop/src-tauri/`, matching where `tauri.conf.json` lives.)

- [ ] **Step 7: Run the tests**

```bash
cd /c/git/OpenSmartDeck/desktop/src-tauri
cargo test install::
```

Expected: `test result: ok. 10 passed` (8 from Task 8 + 2 new `locate_aapt` tests).

- [ ] **Step 8: Commit**

```bash
cd /c/git/OpenSmartDeck
git add scripts/build-apk.sh resources/apk/opensmartdeck.apk desktop/src-tauri/
git commit -m "feat: build and embed the OpenSmartDeck APK, wire install subprocess calls"
```

---

### Task 10: Tauri commands — expose adb/devices/transport/install to Vue

**Files:**
- Create: `desktop/src-tauri/src/commands/mod.rs`
- Create: `desktop/src-tauri/src/commands/state.rs`
- Modify: `desktop/src-tauri/src/lib.rs` (register commands, managed state)
- Create: `desktop/src/services/devices.ts`
- Create: `desktop/src/services/install.ts`

**Interfaces:**
- Consumes: `devices::DeviceRegistry` (Task 3), `adb::{resolve_adb, run, parse_devices_l}` (Tasks 1–2), `install::*` (Tasks 8–9), `transport::supervise_device` (Task 7).
- Produces: Tauri commands `list_devices() -> Vec<DeviceDto>`, `install_and_connect(serial: String) -> Result<(), String>` (runs version-check → install/skip → launch → starts the transport supervisor), each wrapped per the Fase 1 pattern (pure-ish fn + thin `#[tauri::command]`) and called only through `desktop/src/services/{devices,install}.ts` — never `invoke` directly from a `.vue` file. `commands::state::AppState` holds the shared `DeviceRegistry` and per-device cancellation flags behind a `Mutex`, managed via `tauri::Builder::manage`.

- [ ] **Step 1: Write `commands/state.rs`**

```rust
use crate::devices::DeviceRegistry;
use std::collections::HashMap;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

#[derive(Default)]
pub struct AppState {
    pub registry: Mutex<DeviceRegistry>,
    pub cancellations: Mutex<HashMap<String, Arc<AtomicBool>>>,
}
```

- [ ] **Step 2: Write `commands/mod.rs`**

```rust
mod state;

pub use state::AppState;

use crate::adb;
use crate::install;
use crate::transport;
use serde::Serialize;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use tauri::{AppHandle, Manager, State};

#[derive(Debug, Clone, Serialize)]
pub struct DeviceDto {
    pub serial: String,
    pub state: String,
    pub is_emulator: bool,
    pub model: Option<String>,
}

fn adb_path(app: &AppHandle) -> Option<PathBuf> {
    let vendored = app
        .path()
        .resource_dir()
        .map(|d| d.join("resources").join("adb"))
        .unwrap_or_default();
    adb::resolve_adb(
        std::env::var("PATH").ok().as_deref(),
        std::env::var("ANDROID_HOME").ok().as_deref(),
        &vendored,
    )
}

#[tauri::command]
pub fn list_devices(state: State<AppState>) -> Result<Vec<DeviceDto>, String> {
    let adb_bin = std::env::var("ANDROID_ADB_FOR_TEST").ok().map(PathBuf::from);
    let adb_bin = adb_bin
        .or_else(|| adb::resolve_adb(std::env::var("PATH").ok().as_deref(), std::env::var("ANDROID_HOME").ok().as_deref(), std::path::Path::new(".")))
        .ok_or_else(|| "adb not found on PATH or ANDROID_HOME".to_string())?;

    let output = std::process::Command::new(&adb_bin)
        .args(["devices", "-l"])
        .output()
        .map_err(|e| e.to_string())?;
    let entries = adb::parse_devices_l(&String::from_utf8_lossy(&output.stdout));

    let mut registry = state.registry.lock().map_err(|e| e.to_string())?;
    registry.sync(entries);

    Ok(registry
        .list()
        .into_iter()
        .map(|d| DeviceDto {
            serial: d.serial.clone(),
            state: format!("{:?}", d.state),
            is_emulator: d.is_emulator,
            model: d.model.clone(),
        })
        .collect())
}

#[tauri::command]
pub async fn install_and_connect(app: AppHandle, state: State<'_, AppState>, serial: String) -> Result<(), String> {
    let adb_bin = adb_path(&app).ok_or_else(|| "adb not found".to_string())?;
    let android_home = std::env::var("ANDROID_HOME").map_err(|_| "ANDROID_HOME not set".to_string())?;
    let aapt_bin = install::locate_aapt(std::path::Path::new(&android_home)).ok_or_else(|| "aapt not found".to_string())?;

    let apk_path = app
        .path()
        .resource_dir()
        .map_err(|e| e.to_string())?
        .join("resources")
        .join("apk")
        .join("opensmartdeck.apk");

    let badging = install::dump_badging(&aapt_bin, &apk_path).map_err(|e| e.to_string())?;
    let bundled_version = install::apk_version_code_from_badging(&badging).ok_or_else(|| "could not read bundled versionCode".to_string())?;

    let dumpsys = install::dump_installed_package(&adb_bin, &serial).map_err(|e| e.to_string())?;
    let installed_version = install::installed_version_code_from_dumpsys(&dumpsys);

    match install::decide_action(installed_version, bundled_version) {
        install::InstallAction::Skip => {}
        install::InstallAction::Install | install::InstallAction::Update => {
            install::install_or_update(&adb_bin, &serial, &apk_path).map_err(|e| format!("{e:?}"))?;
        }
    }

    install::launch_app(&adb_bin, &serial).map_err(|e| e.to_string())?;

    let used_ports: std::collections::HashSet<u16> = std::collections::HashSet::new(); // single-device MVP; see Task 13 note
    let host_port = transport::allocate_port(18765, &used_ports);

    let cancel = Arc::new(AtomicBool::new(false));
    {
        let mut cancellations = state.cancellations.lock().map_err(|e| e.to_string())?;
        cancellations.insert(serial.clone(), cancel.clone());
    }

    let (inbound_tx, _inbound_rx) = tokio::sync::mpsc::unbounded_channel();
    tokio::spawn(transport::supervise_device(adb_bin, serial, host_port, inbound_tx, cancel));

    Ok(())
}
```

- [ ] **Step 3: Wire commands and state into `lib.rs`**

In `desktop/src-tauri/src/lib.rs`, change:

```rust
pub mod adb;
pub mod devices;
pub mod install;
pub mod protocol;
pub mod transport;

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
```

to:

```rust
pub mod adb;
pub mod commands;
pub mod devices;
pub mod install;
pub mod protocol;
pub mod transport;

use commands::AppState;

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
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            get_protocol_version,
            commands::list_devices,
            commands::install_and_connect,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

(The `#[cfg(test)] mod lib_tests` block below this stays untouched.)

- [ ] **Step 4: Write the TypeScript service wrappers**

`desktop/src/services/devices.ts`:

```typescript
import { invoke } from "@tauri-apps/api/core";

export interface DeviceDto {
  serial: string;
  state: string;
  is_emulator: boolean;
  model: string | null;
}

export async function listDevices(): Promise<DeviceDto[]> {
  return invoke<DeviceDto[]>("list_devices");
}
```

`desktop/src/services/install.ts`:

```typescript
import { invoke } from "@tauri-apps/api/core";

export async function installAndConnect(serial: string): Promise<void> {
  return invoke<void>("install_and_connect", { serial });
}
```

- [ ] **Step 5: Verify the crate and frontend build**

```bash
cd /c/git/OpenSmartDeck/desktop/src-tauri
cargo build
cd /c/git/OpenSmartDeck/desktop
npm run build
```

Expected: both exit 0. (No new unit tests here — this task is Tauri wiring over already-tested pieces; Task 14 exercises it live.)

- [ ] **Step 6: Commit**

```bash
cd /c/git/OpenSmartDeck
git add desktop/
git commit -m "feat: expose device listing and install-and-connect as Tauri commands"
```

---

### Task 11: Minimal Vue UI to drive devices/install

**Files:**
- Create: `desktop/src/components/DevicesPanel.vue`
- Modify: `desktop/src/App.vue` (render `DevicesPanel`)

**Interfaces:**
- Consumes: `desktop/src/services/{devices,install}.ts` (Task 10).
- Produces: a visible, clickable way to list devices and trigger install+connect, for manual verification in Task 14. No new Rust interfaces.

- [ ] **Step 1: Write `DevicesPanel.vue`**

```vue
<script setup lang="ts">
import { ref } from "vue";
import { listDevices, type DeviceDto } from "../services/devices";
import { installAndConnect } from "../services/install";

const devices = ref<DeviceDto[]>([]);
const status = ref<string>("");

async function refresh() {
  status.value = "Procurando dispositivos...";
  devices.value = await listDevices();
  status.value = `${devices.value.length} dispositivo(s) encontrado(s)`;
}

async function connect(serial: string) {
  status.value = `Instalando/conectando em ${serial}...`;
  try {
    await installAndConnect(serial);
    status.value = `Conectado a ${serial}`;
  } catch (e) {
    status.value = `Erro ao conectar em ${serial}: ${e}`;
  }
}
</script>

<template>
  <section>
    <button @click="refresh">Procurar dispositivos</button>
    <p>{{ status }}</p>
    <ul>
      <li v-for="d in devices" :key="d.serial">
        {{ d.model ?? d.serial }} — {{ d.state }}
        <button :disabled="d.state !== 'Device'" @click="connect(d.serial)">Instalar/Conectar</button>
      </li>
    </ul>
  </section>
</template>
```

- [ ] **Step 2: Render it from `App.vue`**

In `desktop/src/App.vue`, add the import and the component to the template (keep the existing protocol-version display from Fase 1 untouched):

```vue
<script setup lang="ts">
import { ref, onMounted } from "vue";
import { getProtocolVersion } from "./services/protocol";
import DevicesPanel from "./components/DevicesPanel.vue";

const protocolVersion = ref<number | null>(null);

onMounted(async () => {
  protocolVersion.value = await getProtocolVersion();
});
</script>

<template>
  <main class="container">
    <h1>OpenSmartDeck</h1>
    <p>Protocol version: {{ protocolVersion ?? "loading..." }}</p>
    <DevicesPanel />
  </main>
</template>

<style scoped>
.container {
  font-family: sans-serif;
  background: #121212;
  color: #e0e0e0;
  min-height: 100vh;
  padding: 2rem;
}
</style>
```

- [ ] **Step 3: Type-check and build**

```bash
cd /c/git/OpenSmartDeck/desktop
npm run build
```

Expected: exits 0, no TypeScript errors.

- [ ] **Step 4: Commit**

```bash
cd /c/git/OpenSmartDeck
git add desktop/src/
git commit -m "feat: add minimal devices panel UI to drive install-and-connect"
```

---

### Task 12: Android — `TcpServerThread` + connected/disconnected indicator

**Files:**
- Create: `android/app/src/main/java/com/opensmartdeck/transport/TcpServerThread.java`
- Modify: `android/app/src/main/java/com/opensmartdeck/MainActivity.java`

**Interfaces:**
- Consumes: `com.opensmartdeck.protocol.{MessageParser, ProtocolMessage, HelloMessage, DeviceInfo, Orientation}`, `MessageParser.PingMessage`/`PongMessage` (Fase 1).
- Produces: `TcpServerThread` — binds `127.0.0.1:18765`, accepts repeatedly (never crashes the Activity if the socket drops), answers `ping` with `pong`, sends a `hello` on every new connection built from real `DisplayMetrics`/`Build` fields, and reports connection state via a `Listener` callback that `MainActivity` uses to flip the on-screen indicator. No dashboard yet (Fase 4) — just the scaffolding and visible proof the design's resilience requirement (section 8) holds.

- [ ] **Step 1: Write `TcpServerThread.java`**

```java
package com.opensmartdeck.transport;

import android.util.DisplayMetrics;
import com.opensmartdeck.protocol.DeviceInfo;
import com.opensmartdeck.protocol.HelloMessage;
import com.opensmartdeck.protocol.MessageParser;
import com.opensmartdeck.protocol.Orientation;
import com.opensmartdeck.protocol.ProtocolMessage;

import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.io.OutputStream;
import java.net.InetAddress;
import java.net.ServerSocket;
import java.net.Socket;
import java.nio.charset.StandardCharsets;

public class TcpServerThread extends Thread {

    public static final int PORT = 18765;
    private static final int PROTOCOL_VERSION = 1;

    public interface Listener {
        void onConnected();
        void onDisconnected();
    }

    private final Listener listener;
    private final DisplayMetrics displayMetrics;
    private volatile boolean running = true;
    private ServerSocket serverSocket;

    public TcpServerThread(Listener listener, DisplayMetrics displayMetrics) {
        this.listener = listener;
        this.displayMetrics = displayMetrics;
    }

    public void shutdown() {
        running = false;
        try {
            if (serverSocket != null) {
                serverSocket.close();
            }
        } catch (IOException ignored) {
        }
    }

    @Override
    public void run() {
        try {
            serverSocket = new ServerSocket(PORT, 50, InetAddress.getByName("127.0.0.1"));
        } catch (IOException e) {
            return; // nothing we can do without the listening socket; caller sees no onConnected
        }

        while (running) {
            try (Socket socket = serverSocket.accept()) {
                handleConnection(socket);
            } catch (IOException e) {
                if (!running) {
                    break; // shutdown() closed the server socket; exit cleanly
                }
                // accept() or the connection itself failed: loop back and
                // keep listening, never let the Activity crash over this.
            }
        }
    }

    private void handleConnection(Socket socket) throws IOException {
        listener.onConnected();
        try {
            OutputStream out = socket.getOutputStream();
            sendHello(out);

            BufferedReader reader = new BufferedReader(new InputStreamReader(socket.getInputStream(), StandardCharsets.UTF_8));
            String line;
            while ((line = reader.readLine()) != null) {
                ProtocolMessage message = MessageParser.parse(line);
                if (message instanceof MessageParser.PingMessage) {
                    sendPong(out);
                }
                // config/sensors handling arrives in later phases.
            }
        } finally {
            listener.onDisconnected();
        }
    }

    private void sendHello(OutputStream out) throws IOException {
        boolean landscape = displayMetrics.widthPixels >= displayMetrics.heightPixels;
        DeviceInfo device = new DeviceInfo(
                android.os.Build.MODEL,
                android.os.Build.VERSION.RELEASE,
                android.os.Build.VERSION.SDK_INT,
                displayMetrics.widthPixels,
                displayMetrics.heightPixels,
                (int) displayMetrics.densityDpi,
                landscape ? Orientation.LANDSCAPE : Orientation.PORTRAIT
        );
        HelloMessage hello = new HelloMessage(PROTOCOL_VERSION, device);
        writeLine(out, hello.toJson().toString());
    }

    private void sendPong(OutputStream out) throws IOException {
        writeLine(out, new MessageParser.PongMessage().toJson().toString());
    }

    private void writeLine(OutputStream out, String json) throws IOException {
        out.write((json + "\n").getBytes(StandardCharsets.UTF_8));
        out.flush();
    }
}
```

- [ ] **Step 2: Wire it into `MainActivity`**

Replace the full contents of `android/app/src/main/java/com/opensmartdeck/MainActivity.java` with:

```java
package com.opensmartdeck;

import android.app.Activity;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.util.DisplayMetrics;
import android.view.WindowManager;
import android.widget.TextView;
import com.opensmartdeck.transport.TcpServerThread;

public class MainActivity extends Activity implements TcpServerThread.Listener {

    private TextView label;
    private TcpServerThread server;
    private final Handler uiHandler = new Handler(Looper.getMainLooper());

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);

        label = new TextView(this);
        setContentView(label);
        setIndicator(false);

        DisplayMetrics metrics = getResources().getDisplayMetrics();
        server = new TcpServerThread(this, metrics);
        server.start();
    }

    @Override
    protected void onDestroy() {
        super.onDestroy();
        if (server != null) {
            server.shutdown();
        }
    }

    @Override
    public void onConnected() {
        uiHandler.post(() -> setIndicator(true));
    }

    @Override
    public void onDisconnected() {
        uiHandler.post(() -> setIndicator(false));
    }

    private void setIndicator(boolean connected) {
        label.setText(connected ? "OpenSmartDeck – Conectado" : "OpenSmartDeck – Desconectado");
    }
}
```

- [ ] **Step 3: Build the debug APK and confirm it still assembles**

```bash
cd /c/git/OpenSmartDeck/android
JAVA_HOME="/c/Program Files/Eclipse Adoptium/jdk-17.0.18.8-hotspot" ./gradlew assembleDebug
```

Expected: `BUILD SUCCESSFUL`.

- [ ] **Step 4: Rebuild the embedded APK artifact from Task 9**

```bash
cd /c/git/OpenSmartDeck
./scripts/build-apk.sh
```

Expected: `resources/apk/opensmartdeck.apk` updated with the new `TcpServerThread`/`MainActivity` code.

- [ ] **Step 5: Commit**

```bash
cd /c/git/OpenSmartDeck
git add android/ resources/apk/opensmartdeck.apk
git commit -m "feat: add Android TcpServerThread with resilient accept loop and hello/pong"
```

---

### Task 13: AVD creation + emulator helper script

**Files:**
- Create: `scripts/create-avd.sh`
- Create: `scripts/run-emulator.sh`

**Interfaces:**
- Consumes: nothing from earlier tasks.
- Produces: the `OpenSmartDeck_Tablet7` AVD on this machine (one-time environment setup, not a repo artifact) and `scripts/run-emulator.sh`, which Task 14's integration test instructions reference to boot it.

- [ ] **Step 1: Write `scripts/create-avd.sh`**

```bash
#!/usr/bin/env bash
# One-time setup: creates the OpenSmartDeck_Tablet7 AVD (1024x600,
# density 160 — matching protocol/examples/hello.json's fixture values)
# on the only system image available on this machine.
set -euo pipefail

AVD_NAME="OpenSmartDeck_Tablet7"
SDK_ROOT="${ANDROID_HOME:?ANDROID_HOME must be set}"
IMAGE="system-images;android-36;google_apis;x86_64"

echo "no" | "$SDK_ROOT/cmdline-tools/latest/bin/avdmanager" create avd \
  -n "$AVD_NAME" \
  -k "$IMAGE" \
  -d "pixel_tablet" \
  --force

CONFIG="$HOME/.android/avd/$AVD_NAME.avd/config.ini"
sed -i \
  -e '/^hw.lcd.width=/d' \
  -e '/^hw.lcd.height=/d' \
  -e '/^hw.lcd.density=/d' \
  -e '/^skin.name=/d' \
  "$CONFIG"
{
  echo "hw.lcd.width=1024"
  echo "hw.lcd.height=600"
  echo "hw.lcd.density=160"
  echo "skin.name=1024x600"
} >> "$CONFIG"

echo "Created $AVD_NAME, 1024x600 @160dpi"
```

- [ ] **Step 2: Run it**

```bash
cd /c/git/OpenSmartDeck
chmod +x scripts/create-avd.sh
./scripts/create-avd.sh
```

Expected: no error; `$HOME/.android/avd/OpenSmartDeck_Tablet7.avd/` directory created; `$ANDROID_HOME/emulator/emulator -list-avds` now lists `OpenSmartDeck_Tablet7` alongside the pre-existing `Pixel_8`/`Television`.

- [ ] **Step 3: Write `scripts/run-emulator.sh`**

```bash
#!/usr/bin/env bash
# Boots the OpenSmartDeck_Tablet7 AVD in the foreground. Used manually and
# by Task 14's integration test instructions. Ctrl-C to stop.
set -euo pipefail

SDK_ROOT="${ANDROID_HOME:?ANDROID_HOME must be set}"
"$SDK_ROOT/emulator/emulator" -avd OpenSmartDeck_Tablet7 -netdelay none -netspeed full
```

- [ ] **Step 4: Smoke-test boot**

```bash
cd /c/git/OpenSmartDeck
chmod +x scripts/run-emulator.sh
./scripts/run-emulator.sh &
EMULATOR_PID=$!
"$ANDROID_HOME/platform-tools/adb" wait-for-device
"$ANDROID_HOME/platform-tools/adb" shell wm size
kill $EMULATOR_PID
```

Expected: `wm size` prints `Physical size: 1024x600` (confirming the config.ini edit took effect), then the emulator is stopped.

- [ ] **Step 5: Commit**

```bash
cd /c/git/OpenSmartDeck
git add scripts/create-avd.sh scripts/run-emulator.sh
git commit -m "feat: add AVD creation and emulator launch scripts for OpenSmartDeck_Tablet7"
```

---

### Task 14: Emulator integration test — prove the chain end-to-end

**Files:**
- Create: `desktop/src-tauri/tests/integration_transport.rs`

**Interfaces:**
- Consumes: `adb::resolve_adb`, `install::{locate_aapt, dump_badging, apk_version_code_from_badging, dump_installed_package, installed_version_code_from_dumpsys, decide_action, install_or_update, launch_app}`, `transport::DeviceConnection`, `protocol::Message` — i.e., every module this plan built, driven together against a real emulator.
- Produces: nothing consumed by later work (this phase's final task) — it's the proof the Phase 2 exit criteria hold.

This test needs a **booted** `OpenSmartDeck_Tablet7` emulator (Task 13) and is marked `#[ignore]` so plain `cargo test` (CI-safe, no emulator required) stays green; it's run explicitly on demand.

- [ ] **Step 1: Write the integration test**

`desktop/src-tauri/tests/integration_transport.rs`:

```rust
use desktop_lib::adb;
use desktop_lib::install;
use desktop_lib::protocol::Message;
use desktop_lib::transport::DeviceConnection;
use std::path::PathBuf;
use std::time::Duration;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn find_emulator_serial(adb_path: &std::path::Path) -> String {
    let output = std::process::Command::new(adb_path).args(["devices", "-l"]).output().unwrap();
    let text = String::from_utf8_lossy(&output.stdout);
    let entries = adb::parse_devices_l(&text);
    entries
        .into_iter()
        .find(|e| e.is_emulator)
        .expect("no emulator attached — run scripts/run-emulator.sh first")
        .serial
}

#[test]
#[ignore = "requires a booted OpenSmartDeck_Tablet7 emulator; run with: cargo test --test integration_transport -- --ignored"]
fn installs_apk_and_completes_ping_pong_handshake() {
    let adb_path = adb::resolve_adb(
        std::env::var("PATH").ok().as_deref(),
        std::env::var("ANDROID_HOME").ok().as_deref(),
        &repo_root().join("resources/adb"),
    )
    .expect("adb not found");

    let serial = find_emulator_serial(&adb_path);

    let android_home = std::env::var("ANDROID_HOME").expect("ANDROID_HOME must be set");
    let aapt_path = install::locate_aapt(std::path::Path::new(&android_home)).expect("aapt not found");
    let apk_path = repo_root().join("resources/apk/opensmartdeck.apk");

    let badging = install::dump_badging(&aapt_path, &apk_path).unwrap();
    let bundled_version = install::apk_version_code_from_badging(&badging).expect("could not read bundled versionCode");

    let dumpsys = install::dump_installed_package(&adb_path, &serial).unwrap();
    let installed_version = install::installed_version_code_from_dumpsys(&dumpsys);

    match install::decide_action(installed_version, bundled_version) {
        install::InstallAction::Skip => {}
        _ => install::install_or_update(&adb_path, &serial, &apk_path).expect("install failed"),
    }
    install::launch_app(&adb_path, &serial).expect("launch failed");

    // Give the app a moment to bind its TcpServerThread before forwarding.
    std::thread::sleep(Duration::from_secs(2));

    let runtime = tokio::runtime::Runtime::new().unwrap();
    runtime.block_on(async move {
        let mut connection = DeviceConnection::connect(adb_path, serial, 18765)
            .await
            .expect("failed to connect over adb forward");

        let hello = tokio::time::timeout(Duration::from_secs(5), connection.inbound.recv())
            .await
            .expect("timed out waiting for hello")
            .expect("connection closed before hello arrived");
        match hello {
            Message::Hello(h) => {
                assert_eq!(h.protocol_version, 1);
                assert!(h.device.width > 0 && h.device.height > 0);
            }
            other => panic!("expected Hello, got {other:?}"),
        }

        connection.outbound.send(Message::Ping).expect("failed to send ping");
        let pong = tokio::time::timeout(Duration::from_secs(5), connection.inbound.recv())
            .await
            .expect("timed out waiting for pong")
            .expect("connection closed before pong arrived");
        assert_eq!(pong, Message::Pong, "expected Pong in response to Ping, got {pong:?}");
    });
}
```

- [ ] **Step 2: Run it manually (requires the emulator booted per Task 13)**

```bash
cd /c/git/OpenSmartDeck
./scripts/run-emulator.sh &
"$ANDROID_HOME/platform-tools/adb" wait-for-device
cd desktop/src-tauri
cargo test --test integration_transport -- --ignored --nocapture
```

Expected: `test installs_apk_and_completes_ping_pong_handshake ... ok`. Capture this output (redirect to a file, e.g. `tests/reports/fase2-integration-$(date +%Y%m%d).txt`) as the evidence artifact per the design's "funciona de verdade" testing philosophy (section 10) — screenshots are optional for this headless flow, but the captured log is required.

- [ ] **Step 3: Confirm the ignored test doesn't break normal CI runs**

```bash
cd /c/git/OpenSmartDeck/desktop/src-tauri
cargo test
```

Expected: all previously-passing unit tests still pass; `integration_transport` reports as `ignored`, not run.

- [ ] **Step 4: Commit**

```bash
cd /c/git/OpenSmartDeck
git add desktop/src-tauri/tests/
git commit -m "test: add emulator integration test proving install + ping/pong handshake"
```

---

## Phase 2 exit criteria

- `cd desktop/src-tauri && cargo test` passes (all unit tests from Tasks 1–10; the Task 14 integration test reports `ignored`, not failed).
- `cd desktop && npm run build` succeeds with the new `DevicesPanel`.
- `cd android && JAVA_HOME=".../jdk-17.0.18.8-hotspot" ./gradlew assembleDebug` produces an APK with the new `TcpServerThread`.
- `./scripts/build-apk.sh` reproduces `resources/apk/opensmartdeck.apk` from source.
- The `OpenSmartDeck_Tablet7` AVD exists and boots at 1024×600/160dpi (Task 13, Step 4).
- `cargo test --test integration_transport -- --ignored` passes against the booted emulator: APK installs/updates correctly, `hello` arrives with real `DisplayMetrics` data, the heartbeat keeps the connection alive, and a captured log of that run exists under `tests/reports/`.
- `git log --oneline` shows one commit per task, all on top of Fase 1's `cfc2654`.

Phase 3 (real Windows sensor providers — sysinfo/Windows API/NVML — feeding `sensors` messages over this transport) is a separate plan, written after this one is implemented and verified.
