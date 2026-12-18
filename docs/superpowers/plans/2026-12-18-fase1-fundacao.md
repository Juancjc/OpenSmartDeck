# OpenSmartDeck — Fase 1 (Fundação) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Stand up the OpenSmartDeck monorepo skeleton — Tauri 2 + Vue 3 + TS desktop shell, Android Java/Gradle app skeleton, and a versioned protocol (JSON Schema + matching Rust and Java types with round-trip tests) — so later phases (ADB, transport, sensors, dashboard) have a compiling, testable foundation to build on.

**Architecture:** Monorepo with three independent-but-aligned pieces: `protocol/` (language-agnostic JSON Schema + example fixtures, the source of truth), `desktop/src-tauri/src/protocol/` (Rust serde types consuming those fixtures in tests), and `android/app/.../protocol/` (Java `org.json`-based types consuming the same fixtures in tests). Phase 1 proves the contract round-trips correctly in both languages before any networking code exists. The Tauri shell and Android shell are scaffolded but intentionally minimal (one placeholder screen each) — behavior arrives in later phases.

**Tech Stack:** Rust (serde, serde_json), Tauri 2, Vue 3 + TypeScript + Vite, Java 8 language level (Android, `org.json`), Gradle 8.13 + Android Gradle Plugin 8.5.2.

## Global Constraints

- Desktop: Rust + Tauri 2 + Vue 3 + TypeScript + Vite + Serde/Serde JSON (business logic lives in Rust, Vue is presentation-only).
- Android: Java puro, `minSdkVersion 16`, `org.json`, Gradle. No Flutter, React Native, Jetpack Compose, WebView, Kotlin, AndroidX, or heavy graphics libraries.
- Protocol: JSON delimitado por quebra de linha (NDJSON), versionado (`protocol_version`), sem HTTP/WebSocket.
- `targetSdkVersion 28`, `compileSdkVersion 35` (decisões fixadas no design, seção 3).
- Toda ferramenta Android (Gradle/AGP) deve rodar com `JAVA_HOME` apontando para o JBR do Android Studio (`C:\Program Files\Android\Android Studio\jbr`), não o Java 8 do sistema.
- Nenhum valor de sensor é inventado — campos ausentes serializam/desserializam como `null`/`Option::None` (vale a partir da Fase 3, mas os tipos de dados já precisam suportar isso agora).
- Commits frequentes, um por task concluída.

---

### Task 1: Monorepo scaffolding

**Files:**
- Create: `C:\git\OpenSmartDeck\.gitignore`
- Create: `C:\git\OpenSmartDeck\desktop\.gitkeep`
- Create: `C:\git\OpenSmartDeck\android\.gitkeep`
- Create: `C:\git\OpenSmartDeck\protocol\schemas\.gitkeep`
- Create: `C:\git\OpenSmartDeck\protocol\examples\.gitkeep`
- Create: `C:\git\OpenSmartDeck\resources\adb\.gitkeep`
- Create: `C:\git\OpenSmartDeck\resources\apk\.gitkeep`
- Create: `C:\git\OpenSmartDeck\scripts\.gitkeep`
- Create: `C:\git\OpenSmartDeck\tests\.gitkeep`

**Interfaces:**
- Produces: the directory layout every later task writes into. No code interfaces yet.

- [ ] **Step 1: Create the directory skeleton with placeholder keep-files**

Run (from `C:\git\OpenSmartDeck`):

```bash
mkdir -p desktop android protocol/schemas protocol/examples resources/adb resources/apk scripts tests
touch desktop/.gitkeep android/.gitkeep protocol/schemas/.gitkeep protocol/examples/.gitkeep resources/adb/.gitkeep resources/apk/.gitkeep scripts/.gitkeep tests/.gitkeep
```

Expected: no output; `ls` shows all nine top-level/nested directories.

- [ ] **Step 2: Write `.gitignore`**

```gitignore
# Rust / Tauri
/desktop/src-tauri/target/
/desktop/node_modules/
/desktop/dist/

# Android / Gradle
/android/**/build/
/android/.gradle/
/android/local.properties
/android/app/.cxx/

# Keep the embedded APK artifact tracked, ignore stray build output elsewhere
*.apk
!/resources/apk/*.apk

# Editors / OS
.vscode/
.idea/
*.swp
Thumbs.db
.DS_Store
```

- [ ] **Step 3: Verify git sees the new structure**

Run: `git status --short`
Expected: untracked `.gitignore` and the `.gitkeep` files listed (the already-committed `docs/` tree does not reappear).

- [ ] **Step 4: Commit**

```bash
git add .gitignore desktop/.gitkeep android/.gitkeep protocol/schemas/.gitkeep protocol/examples/.gitkeep resources/adb/.gitkeep resources/apk/.gitkeep scripts/.gitkeep tests/.gitkeep
git commit -m "chore: scaffold OpenSmartDeck monorepo directory layout"
```

---

### Task 2: Protocol contracts — JSON Schema + example fixtures

**Files:**
- Create: `protocol/schemas/hello.schema.json`
- Create: `protocol/schemas/config.schema.json`
- Create: `protocol/schemas/sensors.schema.json`
- Create: `protocol/schemas/ping.schema.json`
- Create: `protocol/schemas/pong.schema.json`
- Create: `protocol/examples/hello.json`
- Create: `protocol/examples/config.json`
- Create: `protocol/examples/sensors.json`
- Create: `protocol/examples/ping.json`
- Create: `protocol/examples/pong.json`

**Interfaces:**
- Produces: the canonical example payloads (`protocol/examples/*.json`) that Task 5 (Rust) and Task 6 (Java) load as test fixtures. Field names/types below are final — later tasks must match them exactly.

- [ ] **Step 1: Write the `hello` schema and example**

`protocol/schemas/hello.schema.json`:

```json
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "title": "HelloMessage",
  "type": "object",
  "required": ["type", "protocol_version", "device"],
  "properties": {
    "type": { "const": "hello" },
    "protocol_version": { "type": "integer", "minimum": 1 },
    "device": {
      "type": "object",
      "required": ["model", "android_version", "api_level", "width", "height", "density", "orientation"],
      "properties": {
        "model": { "type": "string" },
        "android_version": { "type": "string" },
        "api_level": { "type": "integer" },
        "width": { "type": "integer" },
        "height": { "type": "integer" },
        "density": { "type": "integer" },
        "orientation": { "enum": ["portrait", "landscape"] }
      }
    }
  }
}
```

`protocol/examples/hello.json`:

```json
{
  "type": "hello",
  "protocol_version": 1,
  "device": {
    "model": "Android Tablet",
    "android_version": "4.1",
    "api_level": 16,
    "width": 800,
    "height": 480,
    "density": 160,
    "orientation": "landscape"
  }
}
```

- [ ] **Step 2: Write the `config` schema and example**

`protocol/schemas/config.schema.json`:

```json
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "title": "ConfigMessage",
  "type": "object",
  "required": ["type", "orientation", "refresh_interval_ms"],
  "properties": {
    "type": { "const": "config" },
    "orientation": { "enum": ["portrait", "landscape"] },
    "refresh_interval_ms": { "type": "integer", "minimum": 100 }
  }
}
```

`protocol/examples/config.json`:

```json
{
  "type": "config",
  "orientation": "landscape",
  "refresh_interval_ms": 1000
}
```

- [ ] **Step 3: Write the `sensors` schema and example**

`protocol/schemas/sensors.schema.json`:

```json
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "title": "SensorsMessage",
  "type": "object",
  "required": ["type", "timestamp", "data"],
  "properties": {
    "type": { "const": "sensors" },
    "timestamp": { "type": "integer" },
    "data": {
      "type": "object",
      "properties": {
        "cpu_usage": { "type": ["number", "null"] },
        "cpu_temperature": { "type": ["number", "null"] },
        "gpu_usage": { "type": ["number", "null"] },
        "gpu_temperature": { "type": ["number", "null"] },
        "ram_usage": { "type": ["number", "null"] },
        "ram_used_mb": { "type": ["integer", "null"] },
        "ram_total_mb": { "type": ["integer", "null"] },
        "disk_usage": { "type": ["number", "null"] },
        "network_download_bps": { "type": ["integer", "null"] },
        "network_upload_bps": { "type": ["integer", "null"] }
      }
    }
  }
}
```

`protocol/examples/sensors.json`:

```json
{
  "type": "sensors",
  "timestamp": 1790000000,
  "data": {
    "cpu_usage": 35.2,
    "cpu_temperature": 52.0,
    "gpu_usage": 68.5,
    "gpu_temperature": 65.0,
    "ram_usage": 42.5,
    "ram_used_mb": 13926,
    "ram_total_mb": 32768,
    "disk_usage": 48.0,
    "network_download_bps": 1048576,
    "network_upload_bps": 131072
  }
}
```

- [ ] **Step 4: Write the `ping`/`pong` schemas and examples**

`protocol/schemas/ping.schema.json`:

```json
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "title": "PingMessage",
  "type": "object",
  "required": ["type"],
  "properties": { "type": { "const": "ping" } }
}
```

`protocol/schemas/pong.schema.json`:

```json
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "title": "PongMessage",
  "type": "object",
  "required": ["type"],
  "properties": { "type": { "const": "pong" } }
}
```

`protocol/examples/ping.json`:

```json
{ "type": "ping" }
```

`protocol/examples/pong.json`:

```json
{ "type": "pong" }
```

- [ ] **Step 5: Remove the now-unneeded `.gitkeep` files and commit**

```bash
rm protocol/schemas/.gitkeep protocol/examples/.gitkeep
git add protocol/
git commit -m "docs: define protocol v1 JSON schemas and example fixtures"
```

---

### Task 3: Tauri 2 + Vue 3 + TypeScript desktop scaffold

**Files:**
- Create: `desktop/` (generated by `create-tauri-app`, template `vue-ts`)
- Modify: nothing outside `desktop/`

**Interfaces:**
- Produces: `desktop/src-tauri/Cargo.toml` (package name `desktop`, lib name `desktop_lib`; already includes `serde`/`serde_json`/`tauri`), `desktop/src-tauri/src/lib.rs` (holds `pub fn run()` and the `#[tauri::command]` functions — Task 5/7 extend this file; Tauri 2's scaffold keeps `main.rs` as a one-line `fn main() { desktop_lib::run() }` that nothing in this plan touches), `desktop/package.json` (npm scripts `dev`/`build`), `desktop/src/App.vue` (Task 7 will edit this to call the protocol-version command).

**Note on generated layout (verified by actually running the scaffold command during planning):** `create-tauri-app@4.7.5` with `--template vue-ts` produces `src-tauri/src/main.rs` + `src-tauri/src/lib.rs` (Tauri 2's mobile-support convention), not a single `main.rs`. `Cargo.toml` already declares `serde = { version = "1", features = ["derive"] }` and `serde_json = "1"` — Task 5 does not need to add them.

- [ ] **Step 1: Remove the scaffolding placeholder and generate the project**

```bash
cd /c/git/OpenSmartDeck
rm -f desktop/.gitkeep
npm create tauri-app@latest desktop -- --manager npm --template vue-ts --identifier com.opensmartdeck.desktop -y
```

Expected: command exits 0 and `desktop/` now contains `src/`, `src-tauri/`, `package.json`, `index.html`, `vite.config.ts`.

- [ ] **Step 2: Install JS dependencies**

```bash
cd /c/git/OpenSmartDeck/desktop
npm install
```

Expected: exits 0, creates `desktop/node_modules/` and `desktop/package-lock.json`.

- [ ] **Step 3: Verify the Rust side compiles**

```bash
cd /c/git/OpenSmartDeck/desktop/src-tauri
cargo check
```

Expected: `Finished` message, no errors. (First run downloads crates and may take a few minutes.)

- [ ] **Step 4: Verify the TypeScript side type-checks and builds**

```bash
cd /c/git/OpenSmartDeck/desktop
npm run build
```

Expected: exits 0, produces `desktop/dist/`.

- [ ] **Step 5: Commit**

```bash
cd /c/git/OpenSmartDeck
git add desktop/
git commit -m "feat: scaffold Tauri 2 + Vue 3 + TypeScript desktop shell"
```

---

### Task 4: Android Gradle project skeleton

**Files:**
- Create: `android/settings.gradle`
- Create: `android/build.gradle`
- Create: `android/gradle.properties`
- Create: `android/local.properties`
- Create: `android/app/build.gradle`
- Create: `android/app/src/main/AndroidManifest.xml`
- Create: `android/app/src/main/java/com/opensmartdeck/MainActivity.java`
- Create (via `gradle wrapper`): `android/gradlew`, `android/gradlew.bat`, `android/gradle/wrapper/gradle-wrapper.properties`, `android/gradle/wrapper/gradle-wrapper.jar`

**Interfaces:**
- Produces: a buildable `android/app` module. `MainActivity` (package `com.opensmartdeck`) is the attach point Task 6 adds protocol classes next to, and Phase 4 replaces the body of `onCreate` with the real dashboard view.

- [ ] **Step 1: Remove the scaffolding placeholder and bootstrap the Gradle wrapper**

```bash
cd /c/git/OpenSmartDeck
rm -f android/.gitkeep
mkdir -p android/app/src/main/java/com/opensmartdeck
GRADLE_HOME=$(find "$HOME/.gradle/wrapper/dists/gradle-8.13-bin" -maxdepth 2 -type d -iname "gradle-8.13")
"$GRADLE_HOME/bin/gradle" -p android wrapper --gradle-version 8.13 --distribution-type bin
```

Expected: `BUILD SUCCESSFUL`; `android/gradlew`, `android/gradlew.bat`, and `android/gradle/wrapper/` now exist.

- [ ] **Step 2: Write `android/settings.gradle`**

```gradle
include ':app'
```

- [ ] **Step 3: Write `android/build.gradle`**

```gradle
buildscript {
    repositories {
        google()
        mavenCentral()
    }
    dependencies {
        classpath 'com.android.tools.build:gradle:8.5.2'
    }
}

allprojects {
    repositories {
        google()
        mavenCentral()
    }
}
```

- [ ] **Step 4: Write `android/gradle.properties`**

```properties
org.gradle.jvmargs=-Xmx2048m
android.useAndroidX=false
```

- [ ] **Step 5: Write `android/local.properties`**

```properties
sdk.dir=C\:\\Users\\jcjus\\AppData\\Local\\Android\\Sdk
```

- [ ] **Step 6: Write `android/app/build.gradle`**

```gradle
apply plugin: 'com.android.application'

android {
    namespace 'com.opensmartdeck'
    compileSdk 35

    defaultConfig {
        applicationId "com.opensmartdeck"
        minSdkVersion 16
        targetSdkVersion 28
        versionCode 1
        versionName "0.1.0"
    }

    buildTypes {
        release {
            minifyEnabled false
        }
    }

    compileOptions {
        sourceCompatibility JavaVersion.VERSION_1_8
        targetCompatibility JavaVersion.VERSION_1_8
    }
}

dependencies {
    testImplementation 'junit:junit:4.13.2'
    testImplementation 'org.json:json:20231013'
}
```

- [ ] **Step 7: Write `android/app/src/main/AndroidManifest.xml`**

```xml
<?xml version="1.0" encoding="utf-8"?>
<manifest xmlns:android="http://schemas.android.com/apk/res/android">

    <uses-permission android:name="android.permission.INTERNET" />

    <application
        android:allowBackup="true"
        android:label="OpenSmartDeck"
        android:theme="@android:style/Theme.Black.NoTitleBar.Fullscreen">
        <activity
            android:name=".MainActivity"
            android:exported="true"
            android:screenOrientation="unspecified"
            android:configChanges="orientation|screenSize|keyboardHidden">
            <intent-filter>
                <action android:name="android.intent.action.MAIN" />
                <category android:name="android.intent.category.LAUNCHER" />
            </intent-filter>
        </activity>
    </application>
</manifest>
```

- [ ] **Step 8: Write `android/app/src/main/java/com/opensmartdeck/MainActivity.java`**

```java
package com.opensmartdeck;

import android.app.Activity;
import android.os.Bundle;
import android.view.WindowManager;
import android.widget.TextView;

public class MainActivity extends Activity {
    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);

        TextView label = new TextView(this);
        label.setText("OpenSmartDeck");
        setContentView(label);
    }
}
```

- [ ] **Step 9: Build the debug APK**

```bash
cd /c/git/OpenSmartDeck/android
JAVA_HOME="/c/Program Files/Android/Android Studio/jbr" ./gradlew assembleDebug
```

Expected: `BUILD SUCCESSFUL`; `android/app/build/outputs/apk/debug/app-debug.apk` exists.

- [ ] **Step 10: Commit**

```bash
cd /c/git/OpenSmartDeck
git add android/
git commit -m "feat: scaffold Android Java Gradle project skeleton"
```

---

### Task 5: Rust protocol module

**Files:**
- Create: `desktop/src-tauri/src/protocol/mod.rs`
- Create: `desktop/src-tauri/src/protocol/messages.rs`
- Modify: `desktop/src-tauri/src/lib.rs:1-3` (add `mod protocol;`)

**Interfaces:**
- Consumes: fixture files `protocol/examples/{hello,config,sensors,ping,pong}.json` from Task 2.
- Produces: `desktop_lib::protocol::{PROTOCOL_VERSION, Orientation, DeviceInfo, HelloMessage, ConfigMessage, SensorsData, SensorsMessage, Message}`. `Message` is `#[serde(tag = "type")]` with variants `Hello(HelloMessage)`, `Config(ConfigMessage)`, `Sensors(SensorsMessage)`, `Ping`, `Pong`, `Unknown` (catch-all via `#[serde(other)]`). Task 7 calls `protocol::PROTOCOL_VERSION` from `lib.rs`.

- [ ] **Step 1: Write the failing test file with the real type definitions**

`desktop/src-tauri/src/protocol/messages.rs`:

```rust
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
```

`desktop/src-tauri/src/protocol/mod.rs`:

```rust
mod messages;

pub use messages::{
    ConfigMessage, DeviceInfo, HelloMessage, Message, Orientation, SensorsData, SensorsMessage,
    PROTOCOL_VERSION,
};
```

- [ ] **Step 2: Wire the module into the crate**

In `desktop/src-tauri/src/lib.rs`, add as the very first line (above the existing `greet` function — leave `greet`, its `#[tauri::command]`, and `run()` untouched; Task 7 replaces them):

```rust
mod protocol;
```

- [ ] **Step 3: Run the tests and verify they pass**

```bash
cd /c/git/OpenSmartDeck/desktop/src-tauri
cargo test protocol::
```

Expected: `test result: ok. 7 passed`.

- [ ] **Step 4: Commit**

```bash
cd /c/git/OpenSmartDeck
git add desktop/src-tauri/
git commit -m "feat: add Rust protocol v1 message types with fixture round-trip tests"
```

---

### Task 6: Java protocol module (Android side)

**Files:**
- Create: `android/app/src/main/java/com/opensmartdeck/protocol/Orientation.java`
- Create: `android/app/src/main/java/com/opensmartdeck/protocol/DeviceInfo.java`
- Create: `android/app/src/main/java/com/opensmartdeck/protocol/HelloMessage.java`
- Create: `android/app/src/main/java/com/opensmartdeck/protocol/ConfigMessage.java`
- Create: `android/app/src/main/java/com/opensmartdeck/protocol/SensorsData.java`
- Create: `android/app/src/main/java/com/opensmartdeck/protocol/SensorsMessage.java`
- Create: `android/app/src/main/java/com/opensmartdeck/protocol/ProtocolMessage.java`
- Create: `android/app/src/main/java/com/opensmartdeck/protocol/MessageParser.java`
- Create: `android/app/src/test/java/com/opensmartdeck/protocol/MessageParserTest.java`
- Modify: `android/app/build.gradle:1-30` (wire the fixture path into the test task)

**Interfaces:**
- Consumes: fixture files `protocol/examples/{hello,config,sensors,ping,pong}.json` from Task 2 (path injected via the `protocolExamplesDir` system property).
- Produces: `com.opensmartdeck.protocol.MessageParser.parse(String json)` returning a `ProtocolMessage` (one of `HelloMessage`, `ConfigMessage`, `SensorsMessage`, or the singletons `MessageParser.PING`/`MessageParser.PONG`, or `null` for unknown/unparseable types). Phase 2's `TcpServerThread` will call `MessageParser.parse`.

- [ ] **Step 1: Point the Gradle test task at the shared fixtures**

In `android/app/build.gradle`, inside the `android { ... }` block, add:

```gradle
    testOptions {
        unitTests {
            all {
                systemProperty 'protocolExamplesDir', file('../../protocol/examples').absolutePath
            }
        }
    }
```

- [ ] **Step 2: Write `Orientation.java`**

```java
package com.opensmartdeck.protocol;

public enum Orientation {
    PORTRAIT("portrait"),
    LANDSCAPE("landscape");

    private final String wireValue;

    Orientation(String wireValue) {
        this.wireValue = wireValue;
    }

    public String wireValue() {
        return wireValue;
    }

    public static Orientation fromWireValue(String value) {
        for (Orientation o : values()) {
            if (o.wireValue.equals(value)) {
                return o;
            }
        }
        throw new IllegalArgumentException("Unknown orientation: " + value);
    }
}
```

- [ ] **Step 3: Write `DeviceInfo.java`**

```java
package com.opensmartdeck.protocol;

import org.json.JSONException;
import org.json.JSONObject;

public class DeviceInfo {
    public final String model;
    public final String androidVersion;
    public final int apiLevel;
    public final int width;
    public final int height;
    public final int density;
    public final Orientation orientation;

    public DeviceInfo(String model, String androidVersion, int apiLevel, int width, int height,
                       int density, Orientation orientation) {
        this.model = model;
        this.androidVersion = androidVersion;
        this.apiLevel = apiLevel;
        this.width = width;
        this.height = height;
        this.density = density;
        this.orientation = orientation;
    }

    public JSONObject toJson() throws JSONException {
        JSONObject obj = new JSONObject();
        obj.put("model", model);
        obj.put("android_version", androidVersion);
        obj.put("api_level", apiLevel);
        obj.put("width", width);
        obj.put("height", height);
        obj.put("density", density);
        obj.put("orientation", orientation.wireValue());
        return obj;
    }

    public static DeviceInfo fromJson(JSONObject obj) throws JSONException {
        return new DeviceInfo(
                obj.getString("model"),
                obj.getString("android_version"),
                obj.getInt("api_level"),
                obj.getInt("width"),
                obj.getInt("height"),
                obj.getInt("density"),
                Orientation.fromWireValue(obj.getString("orientation"))
        );
    }
}
```

- [ ] **Step 4: Write `HelloMessage.java`**

```java
package com.opensmartdeck.protocol;

import org.json.JSONException;
import org.json.JSONObject;

public class HelloMessage implements ProtocolMessage {
    public final int protocolVersion;
    public final DeviceInfo device;

    public HelloMessage(int protocolVersion, DeviceInfo device) {
        this.protocolVersion = protocolVersion;
        this.device = device;
    }

    @Override
    public String type() {
        return "hello";
    }

    @Override
    public JSONObject toJson() throws JSONException {
        JSONObject obj = new JSONObject();
        obj.put("type", type());
        obj.put("protocol_version", protocolVersion);
        obj.put("device", device.toJson());
        return obj;
    }

    public static HelloMessage fromJson(JSONObject obj) throws JSONException {
        return new HelloMessage(obj.getInt("protocol_version"), DeviceInfo.fromJson(obj.getJSONObject("device")));
    }
}
```

- [ ] **Step 5: Write `ConfigMessage.java`**

```java
package com.opensmartdeck.protocol;

import org.json.JSONException;
import org.json.JSONObject;

public class ConfigMessage implements ProtocolMessage {
    public final Orientation orientation;
    public final long refreshIntervalMs;

    public ConfigMessage(Orientation orientation, long refreshIntervalMs) {
        this.orientation = orientation;
        this.refreshIntervalMs = refreshIntervalMs;
    }

    @Override
    public String type() {
        return "config";
    }

    @Override
    public JSONObject toJson() throws JSONException {
        JSONObject obj = new JSONObject();
        obj.put("type", type());
        obj.put("orientation", orientation.wireValue());
        obj.put("refresh_interval_ms", refreshIntervalMs);
        return obj;
    }

    public static ConfigMessage fromJson(JSONObject obj) throws JSONException {
        return new ConfigMessage(Orientation.fromWireValue(obj.getString("orientation")), obj.getLong("refresh_interval_ms"));
    }
}
```

- [ ] **Step 6: Write `SensorsData.java`**

```java
package com.opensmartdeck.protocol;

import org.json.JSONException;
import org.json.JSONObject;

public class SensorsData {
    public final Double cpuUsage;
    public final Double cpuTemperature;
    public final Double gpuUsage;
    public final Double gpuTemperature;
    public final Double ramUsage;
    public final Long ramUsedMb;
    public final Long ramTotalMb;
    public final Double diskUsage;
    public final Long networkDownloadBps;
    public final Long networkUploadBps;

    public SensorsData(Double cpuUsage, Double cpuTemperature, Double gpuUsage, Double gpuTemperature,
                        Double ramUsage, Long ramUsedMb, Long ramTotalMb, Double diskUsage,
                        Long networkDownloadBps, Long networkUploadBps) {
        this.cpuUsage = cpuUsage;
        this.cpuTemperature = cpuTemperature;
        this.gpuUsage = gpuUsage;
        this.gpuTemperature = gpuTemperature;
        this.ramUsage = ramUsage;
        this.ramUsedMb = ramUsedMb;
        this.ramTotalMb = ramTotalMb;
        this.diskUsage = diskUsage;
        this.networkDownloadBps = networkDownloadBps;
        this.networkUploadBps = networkUploadBps;
    }

    private static void putNullable(JSONObject obj, String key, Object value) throws JSONException {
        obj.put(key, value == null ? JSONObject.NULL : value);
    }

    private static Double getNullableDouble(JSONObject obj, String key) throws JSONException {
        return obj.isNull(key) || !obj.has(key) ? null : obj.getDouble(key);
    }

    private static Long getNullableLong(JSONObject obj, String key) throws JSONException {
        return obj.isNull(key) || !obj.has(key) ? null : obj.getLong(key);
    }

    public JSONObject toJson() throws JSONException {
        JSONObject obj = new JSONObject();
        putNullable(obj, "cpu_usage", cpuUsage);
        putNullable(obj, "cpu_temperature", cpuTemperature);
        putNullable(obj, "gpu_usage", gpuUsage);
        putNullable(obj, "gpu_temperature", gpuTemperature);
        putNullable(obj, "ram_usage", ramUsage);
        putNullable(obj, "ram_used_mb", ramUsedMb);
        putNullable(obj, "ram_total_mb", ramTotalMb);
        putNullable(obj, "disk_usage", diskUsage);
        putNullable(obj, "network_download_bps", networkDownloadBps);
        putNullable(obj, "network_upload_bps", networkUploadBps);
        return obj;
    }

    public static SensorsData fromJson(JSONObject obj) throws JSONException {
        return new SensorsData(
                getNullableDouble(obj, "cpu_usage"),
                getNullableDouble(obj, "cpu_temperature"),
                getNullableDouble(obj, "gpu_usage"),
                getNullableDouble(obj, "gpu_temperature"),
                getNullableDouble(obj, "ram_usage"),
                getNullableLong(obj, "ram_used_mb"),
                getNullableLong(obj, "ram_total_mb"),
                getNullableDouble(obj, "disk_usage"),
                getNullableLong(obj, "network_download_bps"),
                getNullableLong(obj, "network_upload_bps")
        );
    }
}
```

- [ ] **Step 7: Write `SensorsMessage.java`**

```java
package com.opensmartdeck.protocol;

import org.json.JSONException;
import org.json.JSONObject;

public class SensorsMessage implements ProtocolMessage {
    public final long timestamp;
    public final SensorsData data;

    public SensorsMessage(long timestamp, SensorsData data) {
        this.timestamp = timestamp;
        this.data = data;
    }

    @Override
    public String type() {
        return "sensors";
    }

    @Override
    public JSONObject toJson() throws JSONException {
        JSONObject obj = new JSONObject();
        obj.put("type", type());
        obj.put("timestamp", timestamp);
        obj.put("data", data.toJson());
        return obj;
    }

    public static SensorsMessage fromJson(JSONObject obj) throws JSONException {
        return new SensorsMessage(obj.getLong("timestamp"), SensorsData.fromJson(obj.getJSONObject("data")));
    }
}
```

- [ ] **Step 8: Write `ProtocolMessage.java` and `MessageParser.java`**

```java
package com.opensmartdeck.protocol;

import org.json.JSONException;
import org.json.JSONObject;

public interface ProtocolMessage {
    String type();
    JSONObject toJson() throws JSONException;
}
```

```java
package com.opensmartdeck.protocol;

import org.json.JSONException;
import org.json.JSONObject;

public final class MessageParser {

    public static final class PingMessage implements ProtocolMessage {
        @Override
        public String type() {
            return "ping";
        }

        @Override
        public JSONObject toJson() throws JSONException {
            JSONObject obj = new JSONObject();
            obj.put("type", type());
            return obj;
        }
    }

    public static final class PongMessage implements ProtocolMessage {
        @Override
        public String type() {
            return "pong";
        }

        @Override
        public JSONObject toJson() throws JSONException {
            JSONObject obj = new JSONObject();
            obj.put("type", type());
            return obj;
        }
    }

    private MessageParser() {
    }

    /**
     * @return the parsed message, or null when the type is unrecognized or the payload is malformed.
     */
    public static ProtocolMessage parse(String json) {
        try {
            JSONObject obj = new JSONObject(json);
            String type = obj.getString("type");
            switch (type) {
                case "hello":
                    return HelloMessage.fromJson(obj);
                case "config":
                    return ConfigMessage.fromJson(obj);
                case "sensors":
                    return SensorsMessage.fromJson(obj);
                case "ping":
                    return new PingMessage();
                case "pong":
                    return new PongMessage();
                default:
                    return null;
            }
        } catch (JSONException e) {
            return null;
        }
    }
}
```

- [ ] **Step 9: Write the test file**

`android/app/src/test/java/com/opensmartdeck/protocol/MessageParserTest.java`:

```java
package com.opensmartdeck.protocol;

import org.json.JSONObject;
import org.junit.Test;

import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Paths;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertNull;
import static org.junit.Assert.assertTrue;

public class MessageParserTest {

    private String fixture(String name) throws IOException {
        String dir = System.getProperty("protocolExamplesDir");
        return new String(Files.readAllBytes(Paths.get(dir, name)), StandardCharsets.UTF_8);
    }

    @Test
    public void parsesHelloFixture() throws Exception {
        ProtocolMessage msg = MessageParser.parse(fixture("hello.json"));
        assertTrue(msg instanceof HelloMessage);
        HelloMessage hello = (HelloMessage) msg;
        assertEquals(1, hello.protocolVersion);
        assertEquals("Android Tablet", hello.device.model);
        assertEquals(16, hello.device.apiLevel);
        assertEquals(Orientation.LANDSCAPE, hello.device.orientation);
    }

    @Test
    public void parsesConfigFixture() throws Exception {
        ProtocolMessage msg = MessageParser.parse(fixture("config.json"));
        assertTrue(msg instanceof ConfigMessage);
        ConfigMessage config = (ConfigMessage) msg;
        assertEquals(Orientation.LANDSCAPE, config.orientation);
        assertEquals(1000L, config.refreshIntervalMs);
    }

    @Test
    public void parsesSensorsFixtureWithAllValuesPresent() throws Exception {
        ProtocolMessage msg = MessageParser.parse(fixture("sensors.json"));
        assertTrue(msg instanceof SensorsMessage);
        SensorsMessage sensors = (SensorsMessage) msg;
        assertEquals(1790000000L, sensors.timestamp);
        assertEquals(35.2, sensors.data.cpuUsage, 0.0001);
        assertEquals(Long.valueOf(13926), sensors.data.ramUsedMb);
    }

    @Test
    public void sensorsDataDefaultsMissingFieldsToNull() throws Exception {
        String partial = "{\"type\":\"sensors\",\"timestamp\":1,\"data\":{\"cpu_usage\":12.0}}";
        ProtocolMessage msg = MessageParser.parse(partial);
        SensorsMessage sensors = (SensorsMessage) msg;
        assertEquals(12.0, sensors.data.cpuUsage, 0.0001);
        assertNull(sensors.data.gpuUsage);
        assertNull(sensors.data.ramUsedMb);
    }

    @Test
    public void parsesPingAndPongFixtures() throws Exception {
        assertTrue(MessageParser.parse(fixture("ping.json")) instanceof MessageParser.PingMessage);
        assertTrue(MessageParser.parse(fixture("pong.json")) instanceof MessageParser.PongMessage);
    }

    @Test
    public void roundTripsHelloThroughSerializeAndParse() throws Exception {
        DeviceInfo device = new DeviceInfo("Pixel", "9", 28, 1024, 600, 213, Orientation.PORTRAIT);
        HelloMessage original = new HelloMessage(1, device);
        String json = original.toJson().toString();
        ProtocolMessage parsed = MessageParser.parse(json);
        assertTrue(parsed instanceof HelloMessage);
        HelloMessage reparsed = (HelloMessage) parsed;
        assertEquals(original.protocolVersion, reparsed.protocolVersion);
        assertEquals(original.device.model, reparsed.device.model);
        assertEquals(original.device.orientation, reparsed.device.orientation);
    }

    @Test
    public void unknownMessageTypeReturnsNull() {
        assertNull(MessageParser.parse("{\"type\":\"touch_event\",\"x\":1,\"y\":2}"));
    }

    @Test
    public void malformedJsonReturnsNull() {
        assertNull(MessageParser.parse("not json"));
    }
}
```

- [ ] **Step 10: Run the Java unit tests**

```bash
cd /c/git/OpenSmartDeck/android
JAVA_HOME="/c/Program Files/Android/Android Studio/jbr" ./gradlew :app:testDebugUnitTest --tests "com.opensmartdeck.protocol.*"
```

Expected: `BUILD SUCCESSFUL`, report shows 8 tests passed (view `android/app/build/reports/tests/testDebugUnitTest/index.html` if any fail).

- [ ] **Step 11: Commit**

```bash
cd /c/git/OpenSmartDeck
git add android/
git commit -m "feat: add Java protocol v1 message types with fixture round-trip tests"
```

---

### Task 7: End-to-end plumbing — Tauri command exposes protocol version to Vue

**Files:**
- Modify: `desktop/src-tauri/src/lib.rs` (replace the generated `greet` command with `get_protocol_version`)
- Create: `desktop/src/services/protocol.ts`
- Modify: `desktop/src/App.vue` (display the version returned by the command)

**Interfaces:**
- Consumes: `protocol::PROTOCOL_VERSION` from Task 5 (already wired into `lib.rs` via `mod protocol;` in Task 5 Step 2).
- Produces: Tauri command `get_protocol_version() -> u32`, frontend helper `getProtocolVersion(): Promise<number>` in `desktop/src/services/protocol.ts`. This is the pattern every later command (`adb`, `devices`, `transport`) in Phase 2+ follows: a thin Rust `#[tauri::command]` wrapping a pure function, called from a `src/services/*.ts` wrapper, never `invoke` called directly from a `.vue` file.

- [ ] **Step 1: Write a unit-testable pure function plus the Tauri command wrapper**

Replace the entire contents of `desktop/src-tauri/src/lib.rs` with:

```rust
mod protocol;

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
```

Leave `desktop/src-tauri/src/main.rs` untouched (it stays `fn main() { desktop_lib::run() }`).

- [ ] **Step 2: Run the Rust test**

```bash
cd /c/git/OpenSmartDeck/desktop/src-tauri
cargo test lib_tests::
```

Expected: `test result: ok. 1 passed`.

- [ ] **Step 3: Write the frontend service wrapper**

`desktop/src/services/protocol.ts`:

```typescript
import { invoke } from "@tauri-apps/api/core";

export async function getProtocolVersion(): Promise<number> {
  return invoke<number>("get_protocol_version");
}
```

- [ ] **Step 4: Call it from `App.vue`**

Replace the contents of `desktop/src/App.vue` with:

```vue
<script setup lang="ts">
import { ref, onMounted } from "vue";
import { getProtocolVersion } from "./services/protocol";

const protocolVersion = ref<number | null>(null);

onMounted(async () => {
  protocolVersion.value = await getProtocolVersion();
});
</script>

<template>
  <main class="container">
    <h1>OpenSmartDeck</h1>
    <p>Protocol version: {{ protocolVersion ?? "loading..." }}</p>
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

- [ ] **Step 5: Type-check and build the frontend**

```bash
cd /c/git/OpenSmartDeck/desktop
npm run build
```

Expected: exits 0, no TypeScript errors.

- [ ] **Step 6: Full workspace sanity check**

```bash
cd /c/git/OpenSmartDeck/desktop/src-tauri
cargo test
```

Expected: `test result: ok.` across all tests (protocol + lib_tests), 0 failed.

- [ ] **Step 7: Commit**

```bash
cd /c/git/OpenSmartDeck
git add desktop/
git commit -m "feat: expose protocol version from Rust to Vue via Tauri command"
```

---

## Phase 1 exit criteria

- `cd desktop/src-tauri && cargo test` passes (protocol round-trip + command wiring).
- `cd desktop && npm run build` succeeds.
- `cd android && JAVA_HOME=".../jbr" ./gradlew assembleDebug` produces `app-debug.apk`.
- `cd android && JAVA_HOME=".../jbr" ./gradlew :app:testDebugUnitTest` passes (protocol round-trip).
- `git log --oneline` shows one commit per task, all on top of the design-doc commit.

Phase 2 (ADB detection, APK install, TCP transport over `adb forward`, heartbeat/reconnect) is a separate plan, written after this one is implemented and verified.
