# MyPomodoro Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a desktop pomodoro timer with Tauri 2.x that auto-changes Discord status (Rich Presence + DND), supports multiple profiles, tracks detailed statistics, and lives in the system tray.

**Architecture:** Rust backend (timer engine, Discord integration, SQLite storage, tray, notifications) + vanilla HTML/CSS/JS frontend (timer display, profile management, stats charts, settings). Communication via Tauri commands (frontend→backend) and events (backend→frontend).

**Tech Stack:** Tauri 2.x, Rust, SQLite (rusqlite), discord-rich-presence crate, notify-rust crate, Chart.js (CDN), HTML/CSS/JS vanilla

---

## File Structure

```
MyPomodoro/
├── src-tauri/
│   ├── Cargo.toml
│   ├── tauri.conf.json
│   ├── capabilities/
│   │   └── default.json
│   ├── icons/
│   │   ├── icon.png
│   │   ├── tray-work.png
│   │   ├── tray-break.png
│   │   └── tray-idle.png
│   └── src/
│       ├── main.rs
│       ├── lib.rs
│       ├── timer/
│       │   ├── mod.rs
│       │   └── state.rs
│       ├── discord/
│       │   ├── mod.rs
│       │   ├── rpc.rs
│       │   └── dnd.rs
│       ├── storage/
│       │   ├── mod.rs
│       │   ├── sessions.rs
│       │   ├── profiles.rs
│       │   └── settings.rs
│       ├── tray.rs
│       ├── notifications.rs
│       └── commands.rs
├── src/
│   ├── index.html
│   ├── styles/
│   │   ├── main.css
│   │   ├── timer.css
│   │   ├── profiles.css
│   │   └── stats.css
│   ├── js/
│   │   ├── app.js
│   │   ├── timer.js
│   │   ├── profiles.js
│   │   ├── stats.js
│   │   └── settings.js
│   └── assets/
│       └── sounds/
│           └── bell.wav
└── docs/
    └── superpowers/
        ├── specs/
        │   └── 2026-07-10-mypomodoro-design.md
        └── plans/
            └── 2026-07-10-mypomodoro-implementation.md
```

---

## Task 1: Project Scaffolding

**Files:**
- Create: `src-tauri/Cargo.toml`
- Create: `src-tauri/tauri.conf.json`
- Create: `src-tauri/capabilities/default.json`
- Create: `src-tauri/src/main.rs`
- Create: `src-tauri/src/lib.rs`
- Create: `src/index.html`
- Create: `src/js/app.js`
- Create: `src/styles/main.css`

- [ ] **Step 1: Initialize Tauri project**

Run:
```bash
cd /home/joel/Escritorio/MyPomodoro
cargo tauri init
```

When prompted:
- App name: `MyPomodoro`
- Window title: `MyPomodoro`
- Web assets location: `../src`
- Dev server URL: (leave empty — no dev server for vanilla)
- Frontend dev command: (leave empty)
- Frontend build command: (leave empty)

This creates `src-tauri/` with `Cargo.toml`, `tauri.conf.json`, `src/main.rs`, `src/lib.rs`, and `capabilities/`.

- [ ] **Step 2: Configure tauri.conf.json**

Replace `src-tauri/tauri.conf.json` with:

```json
{
  "$schema": "https://raw.githubusercontent.com/tauri-apps/tauri/dev/crates/tauri-config-schema/schema.json",
  "productName": "MyPomodoro",
  "version": "0.1.0",
  "identifier": "com.mypomodoro.app",
  "build": {
    "frontendDist": "../src"
  },
  "app": {
    "withGlobalTauri": true,
    "security": {
      "csp": null
    },
    "windows": [
      {
        "title": "MyPomodoro",
        "width": 420,
        "height": 640,
        "resizable": true,
        "minWidth": 360,
        "minHeight": 500
      }
    ]
  },
  "bundle": {
    "active": true,
    "targets": "all",
    "icon": [
      "icons/icon.png"
    ]
  }
}
```

- [ ] **Step 3: Configure Cargo.toml dependencies**

Replace `src-tauri/Cargo.toml` with:

```toml
[package]
name = "mypomodoro"
version = "0.1.0"
edition = "2021"

[lib]
name = "mypomodoro_lib"
crate-type = ["staticlib", "cdylib", "rlib"]

[build-dependencies]
tauri-build = { version = "2", features = [] }

[dependencies]
tauri = { version = "2", features = ["tray-icon"] }
tauri-plugin-shell = "2"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
rusqlite = { version = "0.31", features = ["bundled"] }
discord-rich-presence = "0.2"
notify-rust = "4"
reqwest = { version = "0.12", features = ["blocking", "json"] }
chrono = { version = "0.4", features = ["serde"] }
aes-gcm = "0.10"
sha2 = "0.10"
base64 = "0.22"
rand = "0.8"
```

- [ ] **Step 4: Configure capabilities/default.json**

Replace `src-tauri/capabilities/default.json` with:

```json
{
  "$schema": "../gen/schemas/desktop-schema.json",
  "identifier": "default",
  "description": "Capability for the main window",
  "windows": ["main"],
  "permissions": [
    "core:default",
    "core:event:default",
    "core:window:default",
    "core:app:default",
    "core:menu:default",
    "core:tray:default",
    "shell:allow-open"
  ]
}
```

- [ ] **Step 5: Write minimal main.rs**

Replace `src-tauri/src/main.rs` with:

```rust
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    mypomodoro_lib::run();
}
```

- [ ] **Step 6: Write minimal lib.rs**

Replace `src-tauri/src/lib.rs` with:

```rust
pub mod storage;
pub mod timer;
pub mod discord;
pub mod tray;
pub mod notifications;
pub mod commands;

use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .setup(|app| {
            // Initialize SQLite database
            let app_data_dir = app.path().app_data_dir().expect("failed to get app data dir");
            std::fs::create_dir_all(&app_data_dir).expect("failed to create app data dir");
            let db_path = app_data_dir.join("mypomodoro.db");
            let db = storage::init_database(&db_path).expect("failed to init database");
            app.manage(std::sync::Mutex::new(db));

            // Initialize tray
            tray::create_tray(app).expect("failed to create tray");

            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                window.hide().ok();
                api.prevent_close();
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::start_timer,
            commands::pause_timer,
            commands::skip_phase,
            commands::stop_timer,
            commands::get_timer_state,
            commands::get_profiles,
            commands::save_profile,
            commands::delete_profile,
            commands::set_active_profile,
            commands::get_active_profile,
            commands::get_stats,
            commands::get_sessions,
            commands::export_csv,
            commands::get_settings,
            commands::update_setting,
            commands::test_discord_rpc,
            commands::test_discord_dnd,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

- [ ] **Step 7: Create placeholder modules so it compiles**

Create these files with minimal content:

`src-tauri/src/storage/mod.rs`:
```rust
pub mod sessions;
pub mod profiles;
pub mod settings;

use rusqlite::Connection;
use std::path::Path;

pub fn init_database(path: &Path) -> rusqlite::Result<Connection> {
    let conn = Connection::open(path)?;
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS sessions (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            start_time TEXT NOT NULL,
            end_time TEXT NOT NULL,
            duration_seconds INTEGER NOT NULL,
            session_type TEXT NOT NULL,
            completed INTEGER NOT NULL DEFAULT 0,
            label TEXT,
            profile_name TEXT
        );
        CREATE TABLE IF NOT EXISTS profiles (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL UNIQUE,
            work_minutes INTEGER NOT NULL,
            short_break_minutes INTEGER NOT NULL,
            long_break_minutes INTEGER NOT NULL,
            cycles_until_long_break INTEGER NOT NULL,
            is_predefined INTEGER NOT NULL DEFAULT 0,
            is_active INTEGER NOT NULL DEFAULT 0
        );
        CREATE TABLE IF NOT EXISTS settings (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );"
    )?;

    // Insert predefined profiles if they don't exist
    conn.execute(
        "INSERT OR IGNORE INTO profiles (name, work_minutes, short_break_minutes, long_break_minutes, cycles_until_long_break, is_predefined, is_active)
         VALUES ('Clásico', 25, 5, 15, 4, 1, 1)",
        [],
    )?;
    conn.execute(
        "INSERT OR IGNORE INTO profiles (name, work_minutes, short_break_minutes, long_break_minutes, cycles_until_long_break, is_predefined, is_active)
         VALUES ('52/17', 52, 17, 17, 4, 1, 0)",
        [],
    )?;
    conn.execute(
        "INSERT OR IGNORE INTO profiles (name, work_minutes, short_break_minutes, long_break_minutes, cycles_until_long_break, is_predefined, is_active)
         VALUES ('90/20', 90, 20, 20, 3, 1, 0)",
        [],
    )?;

    // Insert default settings if they don't exist
    conn.execute(
        "INSERT OR IGNORE INTO settings (key, value) VALUES ('discord_app_id', '')",
        [],
    )?;
    conn.execute(
        "INSERT OR IGNORE INTO settings (key, value) VALUES ('discord_token', '')",
        [],
    )?;
    conn.execute(
        "INSERT OR IGNORE INTO settings (key, value) VALUES ('sound_enabled', 'true')",
        [],
    )?;
    conn.execute(
        "INSERT OR IGNORE INTO settings (key, value) VALUES ('notifications_enabled', 'true')",
        [],
    )?;
    conn.execute(
        "INSERT OR IGNORE INTO settings (key, value) VALUES ('theme', 'dark')",
        [],
    )?;
    conn.execute(
        "INSERT OR IGNORE INTO settings (key, value) VALUES ('minimize_to_tray', 'true')",
        [],
    )?;

    Ok(conn)
}
```

`src-tauri/src/storage/sessions.rs`:
```rust
use rusqlite::Connection;
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Session {
    pub id: Option<i64>,
    pub start_time: String,
    pub end_time: String,
    pub duration_seconds: i64,
    pub session_type: String,
    pub completed: bool,
    pub label: Option<String>,
    pub profile_name: Option<String>,
}

pub fn insert_session(conn: &Connection, session: &Session) -> rusqlite::Result<i64> {
    conn.execute(
        "INSERT INTO sessions (start_time, end_time, duration_seconds, session_type, completed, label, profile_name)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        rusqlite::params![
            session.start_time,
            session.end_time,
            session.duration_seconds,
            session.session_type,
            session.completed as i32,
            session.label,
            session.profile_name,
        ],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn get_sessions_in_range(conn: &Connection, from: &str, to: &str) -> rusqlite::Result<Vec<Session>> {
    let mut stmt = conn.prepare(
        "SELECT id, start_time, end_time, duration_seconds, session_type, completed, label, profile_name
         FROM sessions WHERE start_time >= ?1 AND start_time <= ?2 ORDER BY start_time DESC"
    )?;
    let sessions = stmt.query_map(rusqlite::params![from, to], |row| {
        Ok(Session {
            id: Some(row.get(0)?),
            start_time: row.get(1)?,
            end_time: row.get(2)?,
            duration_seconds: row.get(3)?,
            session_type: row.get(4)?,
            completed: row.get::<_, i32>(5)? != 0,
            label: row.get(6)?,
            profile_name: row.get(7)?,
        })
    })?;
    sessions.collect()
}

pub fn export_sessions_csv(conn: &Connection, from: &str, to: &str) -> rusqlite::Result<String> {
    let sessions = get_sessions_in_range(conn, from, to)?;
    let mut csv = String::from("id,start_time,end_time,duration_seconds,session_type,completed,label,profile_name\n");
    for s in sessions {
        csv.push_str(&format!(
            "{},{},{},{},{},{},{},{}\n",
            s.id.unwrap_or(0),
            s.start_time,
            s.end_time,
            s.duration_seconds,
            s.session_type,
            s.completed,
            s.label.unwrap_or_default(),
            s.profile_name.unwrap_or_default(),
        ));
    }
    Ok(csv)
}
```

`src-tauri/src/storage/profiles.rs`:
```rust
use rusqlite::Connection;
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Profile {
    pub id: Option<i64>,
    pub name: String,
    pub work_minutes: i64,
    pub short_break_minutes: i64,
    pub long_break_minutes: i64,
    pub cycles_until_long_break: i64,
    pub is_predefined: bool,
    pub is_active: bool,
}

pub fn get_all_profiles(conn: &Connection) -> rusqlite::Result<Vec<Profile>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, work_minutes, short_break_minutes, long_break_minutes, cycles_until_long_break, is_predefined, is_active FROM profiles ORDER BY is_predefined DESC, name ASC"
    )?;
    let profiles = stmt.query_map([], |row| {
        Ok(Profile {
            id: Some(row.get(0)?),
            name: row.get(1)?,
            work_minutes: row.get(2)?,
            short_break_minutes: row.get(3)?,
            long_break_minutes: row.get(4)?,
            cycles_until_long_break: row.get(5)?,
            is_predefined: row.get::<_, i32>(6)? != 0,
            is_active: row.get::<_, i32>(7)? != 0,
        })
    })?;
    profiles.collect()
}

pub fn get_active_profile(conn: &Connection) -> rusqlite::Result<Option<Profile>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, work_minutes, short_break_minutes, long_break_minutes, cycles_until_long_break, is_predefined, is_active FROM profiles WHERE is_active = 1 LIMIT 1"
    )?;
    let mut profiles = stmt.query_map([], |row| {
        Ok(Profile {
            id: Some(row.get(0)?),
            name: row.get(1)?,
            work_minutes: row.get(2)?,
            short_break_minutes: row.get(3)?,
            long_break_minutes: row.get(4)?,
            cycles_until_long_break: row.get(5)?,
            is_predefined: row.get::<_, i32>(6)? != 0,
            is_active: row.get::<_, i32>(7)? != 0,
        })
    })?;
    if let Some(p) = profiles.next() {
        Ok(Some(p?))
    } else {
        Ok(None)
    }
}

pub fn insert_profile(conn: &Connection, profile: &Profile) -> rusqlite::Result<i64> {
    conn.execute(
        "INSERT INTO profiles (name, work_minutes, short_break_minutes, long_break_minutes, cycles_until_long_break, is_predefined, is_active)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        rusqlite::params![
            profile.name,
            profile.work_minutes,
            profile.short_break_minutes,
            profile.long_break_minutes,
            profile.cycles_until_long_break,
            profile.is_predefined as i32,
            profile.is_active as i32,
        ],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn update_profile(conn: &Connection, profile: &Profile) -> rusqlite::Result<()> {
    conn.execute(
        "UPDATE profiles SET name = ?1, work_minutes = ?2, short_break_minutes = ?3, long_break_minutes = ?4, cycles_until_long_break = ?5 WHERE id = ?6",
        rusqlite::params![
            profile.name,
            profile.work_minutes,
            profile.short_break_minutes,
            profile.long_break_minutes,
            profile.cycles_until_long_break,
            profile.id,
        ],
    )?;
    Ok(())
}

pub fn delete_profile(conn: &Connection, id: i64) -> rusqlite::Result<()> {
    conn.execute("DELETE FROM profiles WHERE id = ?1 AND is_predefined = 0", rusqlite::params![id])?;
    Ok(())
}

pub fn set_active_profile(conn: &Connection, id: i64) -> rusqlite::Result<()> {
    conn.execute("UPDATE profiles SET is_active = 0", [])?;
    conn.execute("UPDATE profiles SET is_active = 1 WHERE id = ?1", rusqlite::params![id])?;
    Ok(())
}
```

`src-tauri/src/storage/settings.rs`:
```rust
use rusqlite::Connection;
use std::collections::HashMap;

pub fn get_all_settings(conn: &Connection) -> rusqlite::Result<HashMap<String, String>> {
    let mut stmt = conn.prepare("SELECT key, value FROM settings")?;
    let settings = stmt.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
    })?;
    settings.filter_map(|r| r.ok()).collect()
}

pub fn get_setting(conn: &Connection, key: &str) -> rusqlite::Result<Option<String>> {
    let mut stmt = conn.prepare("SELECT value FROM settings WHERE key = ?1")?;
    let mut result = stmt.query_map(rusqlite::params![key], |row| row.get::<_, String>(0))?;
    if let Some(v) = result.next() {
        Ok(Some(v?))
    } else {
        Ok(None)
    }
}

pub fn set_setting(conn: &Connection, key: &str, value: &str) -> rusqlite::Result<()> {
    conn.execute(
        "INSERT INTO settings (key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value = ?2",
        rusqlite::params![key, value],
    )?;
    Ok(())
}
```

`src-tauri/src/timer/mod.rs`:
```rust
pub mod state;

use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};
use state::{TimerState, Phase};

pub fn start_timer_thread(app: AppHandle, state: Arc<Mutex<TimerState>>) {
    thread::spawn(move || {
        loop {
            thread::sleep(Duration::from_secs(1));
            let mut s = state.lock().unwrap();
            if !s.is_running {
                drop(s);
                continue;
            }

            let elapsed = s.start_instant.unwrap().elapsed().as_secs();
            let total = s.phase_duration_secs;
            let remaining = if elapsed >= total { 0 } else { total - elapsed };

            s.seconds_left = remaining as i64;

            let payload = serde_json::json!({
                "seconds_left": s.seconds_left,
                "total_seconds": s.phase_duration_secs,
                "phase": format!("{:?}", s.phase),
                "cycle": s.current_cycle,
                "total_cycles": s.total_cycles,
            });
            app.emit("timer_tick", payload).ok();

            if remaining == 0 {
                handle_phase_complete(&app, &mut s);
            }
        }
    });
}

fn handle_phase_complete(app: &AppHandle, state: &mut TimerState) {
    let prev_phase = state.phase.clone();
    let next_phase = state.next_phase();
    state.phase = next_phase.clone();
    state.phase_duration_secs = state.get_phase_duration(&next_phase);
    state.start_instant = Some(Instant::now());
    state.seconds_left = state.phase_duration_secs as i64;

    if prev_phase == Phase::Working {
        state.current_cycle += 1;
    }

    let phase_payload = serde_json::json!({
        "new_phase": format!("{:?}", next_phase),
        "previous_phase": format!("{:?}", prev_phase),
        "cycle": state.current_cycle,
        "total_cycles": state.total_cycles,
    });
    app.emit("phase_change", phase_payload).ok();

    if prev_phase == Phase::Working {
        app.emit("cycle_complete", serde_json::json!({
            "cycle": state.current_cycle,
            "total_cycles": state.total_cycles,
        })).ok();
    }

    if state.current_cycle > state.total_cycles && next_phase == Phase::Idle {
        state.is_running = false;
        app.emit("timer_finished", serde_json::json!({
            "completed_cycles": state.current_cycle - 1,
        })).ok();
    }
}
```

`src-tauri/src/timer/state.rs`:
```rust
use std::time::Instant;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Phase {
    Idle,
    Working,
    ShortBreak,
    LongBreak,
    Paused,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimerState {
    pub phase: Phase,
    pub is_running: bool,
    pub seconds_left: i64,
    pub phase_duration_secs: u64,
    pub current_cycle: i64,
    pub total_cycles: i64,
    pub start_instant: Option<Instant>,
    pub work_secs: u64,
    pub short_break_secs: u64,
    pub long_break_secs: u64,
    pub label: Option<String>,
    pub profile_name: Option<String>,
}

impl Default for TimerState {
    fn default() -> Self {
        Self {
            phase: Phase::Idle,
            is_running: false,
            seconds_left: 0,
            phase_duration_secs: 0,
            current_cycle: 0,
            total_cycles: 4,
            start_instant: None,
            work_secs: 25 * 60,
            short_break_secs: 5 * 60,
            long_break_secs: 15 * 60,
            label: None,
            profile_name: None,
        }
    }
}

impl TimerState {
    pub fn next_phase(&self) -> Phase {
        match self.phase {
            Phase::Idle | Phase::Paused => Phase::Working,
            Phase::Working => {
                if self.current_cycle + 1 >= self.total_cycles {
                    Phase::LongBreak
                } else {
                    Phase::ShortBreak
                }
            }
            Phase::ShortBreak => Phase::Working,
            Phase::LongBreak => Phase::Idle,
        }
    }

    pub fn get_phase_duration(&self, phase: &Phase) -> u64 {
        match phase {
            Phase::Working => self.work_secs,
            Phase::ShortBreak => self.short_break_secs,
            Phase::LongBreak => self.long_break_secs,
            Phase::Idle => 0,
            Phase::Paused => 0,
        }
    }
}
```

`src-tauri/src/discord/mod.rs`:
```rust
pub mod rpc;
pub mod dnd;
```

`src-tauri/src/discord/rpc.rs`:
```rust
use discord_rich_presence::{DiscordIpcClient, DiscordIpc, activity};
use std::sync::Mutex;

pub struct RpcManager {
    client: Option<Mutex<DiscordIpcClient>>,
    app_id: String,
}

impl RpcManager {
    pub fn new(app_id: &str) -> Self {
        Self {
            client: None,
            app_id: app_id.to_string(),
        }
    }

    pub fn connect(&mut self) -> Result<(), String> {
        if self.app_id.is_empty() {
            return Err("No Discord App ID configured".to_string());
        }
        let mut client = DiscordIpcClient::new(&self.app_id)
            .map_err(|e| format!("Failed to create Discord client: {}", e))?;
        client.connect()
            .map_err(|e| format!("Failed to connect to Discord: {}", e))?;
        self.client = Some(Mutex::new(client));
        Ok(())
    }

    pub fn update_activity(&self, state: &str, details: &str, end_timestamp: Option<i64>) -> Result<(), String> {
        if let Some(client) = &self.client {
            let mut c = client.lock().map_err(|e| format!("Lock error: {}", e))?;
            let mut activity = activity::Activity::new()
                .state(state)
                .details(details);
            if let Some(end_ts) = end_timestamp {
                activity = activity.timestamps(
                    activity::Timestamps::new().end(end_ts),
                );
            }
            c.set_activity(activity)
                .map_err(|e| format!("Failed to set activity: {}", e))?;
        }
        Ok(())
    }

    pub fn clear_activity(&self) -> Result<(), String> {
        if let Some(client) = &self.client {
            let mut c = client.lock().map_err(|e| format!("Lock error: {}", e))?;
            c.clear_activity()
                .map_err(|e| format!("Failed to clear activity: {}", e))?;
        }
        Ok(())
    }

    pub fn disconnect(&mut self) {
        if let Some(client) = self.client.take() {
            if let Ok(mut c) = client.lock() {
                let _ = c.close();
            }
        }
    }
}
```

`src-tauri/src/discord/dnd.rs`:
```rust
use reqwest::blocking::Client;

pub struct DndManager {
    client: Client,
    token: String,
    saved_status: Option<String>,
}

impl DndManager {
    pub fn new(token: &str) -> Self {
        Self {
            client: Client::new(),
            token: token.to_string(),
            saved_status: None,
        }
    }

    pub fn save_current_status(&mut self) -> Result<(), String> {
        if self.token.is_empty() {
            return Err("No Discord token configured".to_string());
        }
        let resp = self.client
            .get("https://discord.com/api/v9/users/@me/settings")
            .header("Authorization", &self.token)
            .send()
            .map_err(|e| format!("Request error: {}", e))?;

        if !resp.status().is_success() {
            return Err(format!("Discord API error: {}", resp.status()));
        }

        let body: serde_json::Value = resp.json()
            .map_err(|e| format!("Parse error: {}", e))?;
        self.saved_status = body.get("status")
            .and_then(|s| s.as_str())
            .map(|s| s.to_string());
        Ok(())
    }

    pub fn set_dnd(&self) -> Result<(), String> {
        if self.token.is_empty() {
            return Err("No Discord token configured".to_string());
        }
        let resp = self.client
            .patch("https://discord.com/api/v9/users/@me/settings")
            .header("Authorization", &self.token)
            .header("Content-Type", "application/json")
            .body(r#"{"status":"dnd"}"#)
            .send()
            .map_err(|e| format!("Request error: {}", e))?;

        if !resp.status().is_success() {
            return Err(format!("Discord API error: {}", resp.status()));
        }
        Ok(())
    }

    pub fn restore_status(&self) -> Result<(), String> {
        if self.token.is_empty() {
            return Err("No Discord token configured".to_string());
        }
        let status = self.saved_status.as_deref().unwrap_or("online");
        let body = format!(r#"{{"status":"{}"}}"#, status);
        let resp = self.client
            .patch("https://discord.com/api/v9/users/@me/settings")
            .header("Authorization", &self.token)
            .header("Content-Type", "application/json")
            .body(body)
            .send()
            .map_err(|e| format!("Request error: {}", e))?;

        if !resp.status().is_success() {
            return Err(format!("Discord API error: {}", resp.status()));
        }
        Ok(())
    }
}
```

`src-tauri/src/tray.rs`:
```rust
use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    Manager,
};

pub fn create_tray(app: &tauri::AppHandle) -> tauri::Result<()> {
    let start = MenuItem::with_id(app, "start", "Start", true, None::<&str>)?;
    let pause = MenuItem::with_id(app, "pause", "Pause", true, None::<&str>)?;
    let skip = MenuItem::with_id(app, "skip", "Skip Phase", true, None::<&str>)?;
    let show = MenuItem::with_id(app, "show", "Show Window", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;

    let menu = Menu::with_items(app, &[&start, &pause, &skip, &show, &quit])?;

    TrayIconBuilder::with_id("main-tray")
        .tooltip("MyPomodoro")
        .icon(app.default_window_icon().unwrap().clone())
        .menu(&menu)
        .on_menu_event(move |app, event| {
            match event.id().as_ref() {
                "start" => {
                    let state = app.state::<std::sync::Mutex<crate::timer::state::TimerState>>();
                    let mut s = state.lock().unwrap();
                    s.is_running = true;
                    s.phase = crate::timer::state::Phase::Working;
                    s.start_instant = Some(std::time::Instant::now());
                }
                "pause" => {
                    let state = app.state::<std::sync::Mutex<crate::timer::state::TimerState>>();
                    let mut s = state.lock().unwrap();
                    s.is_running = false;
                }
                "skip" => {
                    let state = app.state::<std::sync::Mutex<crate::timer::state::TimerState>>();
                    let mut s = state.lock().unwrap();
                    let next = s.next_phase();
                    s.phase = next.clone();
                    s.phase_duration_secs = s.get_phase_duration(&next);
                    s.start_instant = Some(std::time::Instant::now());
                    s.seconds_left = s.phase_duration_secs as i64;
                }
                "show" => {
                    if let Some(window) = app.get_webview_window("main") {
                        window.show().ok();
                        window.set_focus().ok();
                    }
                }
                "quit" => {
                    app.exit(0);
                }
                _ => {}
            }
        })
        .build(app)?;

    Ok(())
}
```

`src-tauri/src/notifications.rs`:
```rust
use notify_rust::Notification;

pub fn send_notification(title: &str, body: &str) {
    let _ = Notification::new()
        .summary(title)
        .body(body)
        .appname("MyPomodoro")
        .show();
}

pub fn play_sound() {
    // Play bell sound using system command
    #[cfg(target_os = "linux")]
    {
        let sound_path = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.join("sounds/bell.wav")))
            .unwrap_or_else(|| std::path::PathBuf::from("sounds/bell.wav"));
        if sound_path.exists() {
            std::process::Command::new("aplay")
                .arg(&sound_path)
                .spawn()
                .ok();
        }
    }
}
```

`src-tauri/src/commands.rs`:
```rust
use std::sync::Mutex;
use tauri::{State, AppHandle, Emitter, Manager};
use crate::storage::{sessions, profiles, settings};
use crate::timer::state::{TimerState, Phase};
use crate::discord::rpc::RpcManager;
use crate::discord::dnd::DndManager;
use crate::notifications;
use rusqlite::Connection;

#[tauri::command]
pub fn start_timer(
    app: AppHandle,
    state: State<'_, Mutex<TimerState>>,
    db: State<'_, Mutex<Connection>>,
    label: Option<String>,
) -> Result<(), String> {
    let mut s = state.lock().map_err(|e| e.to_string())?;

    // Load active profile settings if coming from idle
    if s.phase == Phase::Idle {
        let conn = db.lock().map_err(|e| e.to_string())?;
        if let Some(profile) = profiles::get_active_profile(&conn).map_err(|e| e.to_string())? {
            s.work_secs = (profile.work_minutes * 60) as u64;
            s.short_break_secs = (profile.short_break_minutes * 60) as u64;
            s.long_break_secs = (profile.long_break_minutes * 60) as u64;
            s.total_cycles = profile.cycles_until_long_break;
            s.profile_name = Some(profile.name);
        }
        s.phase = Phase::Working;
        s.current_cycle = 0;
    }

    s.label = label;
    s.is_running = true;
    s.phase_duration_secs = s.get_phase_duration(&s.phase);
    s.start_instant = Some(std::time::Instant::now());
    s.seconds_left = s.phase_duration_secs as i64;

    // Discord integration
    let conn = db.lock().map_err(|e| e.to_string())?;
    let app_id = settings::get_setting(&conn, "discord_app_id").map_err(|e| e.to_string())?.unwrap_or_default();
    let token = settings::get_setting(&conn, "discord_token").map_err(|e| e.to_string())?.unwrap_or_default();
    drop(conn);

    if !app_id.is_empty() {
        let mut rpc = RpcManager::new(&app_id);
        if rpc.connect().is_ok() {
            let end_ts = chrono::Utc::now().timestamp() + (s.phase_duration_secs as i64);
            let _ = rpc.update_activity("Trabajando", "Pomodoro en curso", Some(end_ts));
        }
        app.manage(Mutex::new(rpc));
    }

    if !token.is_empty() {
        let mut dnd = DndManager::new(&token);
        if dnd.save_current_status().is_ok() {
            let _ = dnd.set_dnd();
        }
        app.manage(Mutex::new(dnd));
    }

    Ok(())
}

#[tauri::command]
pub fn pause_timer(state: State<'_, Mutex<TimerState>>) -> Result<(), String> {
    let mut s = state.lock().map_err(|e| e.to_string())?;
    s.is_running = false;
    Ok(())
}

#[tauri::command]
pub fn skip_phase(app: AppHandle, state: State<'_, Mutex<TimerState>>) -> Result<(), String> {
    let mut s = state.lock().map_err(|e| e.to_string())?;
    let next = s.next_phase();
    let prev = s.phase.clone();
    s.phase = next.clone();
    s.phase_duration_secs = s.get_phase_duration(&next);
    s.start_instant = Some(std::time::Instant::now());
    s.seconds_left = s.phase_duration_secs as i64;

    if prev == Phase::Working {
        s.current_cycle += 1;
    }

    app.emit("phase_change", serde_json::json!({
        "new_phase": format!("{:?}", next),
        "previous_phase": format!("{:?}", prev),
        "cycle": s.current_cycle,
        "total_cycles": s.total_cycles,
    })).map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
pub fn stop_timer(app: AppHandle, state: State<'_, Mutex<TimerState>>) -> Result<(), String> {
    let mut s = state.lock().map_err(|e| e.to_string())?;
    s.is_running = false;
    s.phase = Phase::Idle;
    s.seconds_left = 0;
    s.current_cycle = 0;
    s.start_instant = None;

    // Restore Discord
    if let Some(rpc_state) = app.try_state::<Mutex<RpcManager>>() {
        let rpc = rpc_state.lock().map_err(|e| e.to_string())?;
        let _ = rpc.clear_activity();
    }
    if let Some(dnd_state) = app.try_state::<Mutex<DndManager>>() {
        let dnd = dnd_state.lock().map_err(|e| e.to_string())?;
        let _ = dnd.restore_status();
    }

    app.emit("timer_finished", serde_json::json!({"completed_cycles": 0})).map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
pub fn get_timer_state(state: State<'_, Mutex<TimerState>>) -> Result<TimerState, String> {
    let s = state.lock().map_err(|e| e.to_string())?;
    Ok(s.clone())
}

#[tauri::command]
pub fn get_profiles(db: State<'_, Mutex<Connection>>) -> Result<Vec<profiles::Profile>, String> {
    let conn = db.lock().map_err(|e| e.to_string())?;
    profiles::get_all_profiles(&conn).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn save_profile(db: State<'_, Mutex<Connection>>, profile: profiles::Profile) -> Result<i64, String> {
    let conn = db.lock().map_err(|e| e.to_string())?;
    if let Some(id) = profile.id {
        profiles::update_profile(&conn, &profile).map_err(|e| e.to_string())?;
        Ok(id)
    } else {
        profiles::insert_profile(&conn, &profile).map_err(|e| e.to_string())
    }
}

#[tauri::command]
pub fn delete_profile(db: State<'_, Mutex<Connection>>, id: i64) -> Result<(), String> {
    let conn = db.lock().map_err(|e| e.to_string())?;
    profiles::delete_profile(&conn, id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn set_active_profile(db: State<'_, Mutex<Connection>>, id: i64) -> Result<(), String> {
    let conn = db.lock().map_err(|e| e.to_string())?;
    profiles::set_active_profile(&conn, id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_active_profile(db: State<'_, Mutex<Connection>>) -> Result<Option<profiles::Profile>, String> {
    let conn = db.lock().map_err(|e| e.to_string())?;
    profiles::get_active_profile(&conn).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_stats(db: State<'_, Mutex<Connection>>, from: String, to: String) -> Result<serde_json::Value, String> {
    let conn = db.lock().map_err(|e| e.to_string())?;
    let sessions_list = sessions::get_sessions_in_range(&conn, &from, &to).map_err(|e| e.to_string())?;

    let total_sessions = sessions_list.len();
    let total_focus_seconds: i64 = sessions_list.iter()
        .filter(|s| s.session_type == "work" && s.completed)
        .map(|s| s.duration_seconds)
        .sum();
    let completed_pomodoros = sessions_list.iter()
        .filter(|s| s.session_type == "work" && s.completed)
        .count();

    // Group by day
    let mut by_day: std::collections::HashMap<String, i64> = std::collections::HashMap::new();
    for s in &sessions_list {
        if s.session_type == "work" && s.completed {
            let day = s.start_time.split('T').next().unwrap_or("").to_string();
            *by_day.entry(day).or_insert(0) += 1;
        }
    }

    // Group by label
    let mut by_label: std::collections::HashMap<String, i64> = std::collections::HashMap::new();
    for s in &sessions_list {
        if s.session_type == "work" && s.completed {
            let label = s.label.clone().unwrap_or("Sin etiqueta".to_string());
            *by_label.entry(label).or_insert(0) += s.duration_seconds;
        }
    }

    Ok(serde_json::json!({
        "total_sessions": total_sessions,
        "total_focus_seconds": total_focus_seconds,
        "completed_pomodoros": completed_pomodoros,
        "by_day": by_day,
        "by_label": by_label,
    }))
}

#[tauri::command]
pub fn get_sessions(db: State<'_, Mutex<Connection>>, from: String, to: String) -> Result<Vec<sessions::Session>, String> {
    let conn = db.lock().map_err(|e| e.to_string())?;
    sessions::get_sessions_in_range(&conn, &from, &to).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn export_csv(db: State<'_, Mutex<Connection>>, from: String, to: String) -> Result<String, String> {
    let conn = db.lock().map_err(|e| e.to_string())?;
    sessions::export_sessions_csv(&conn, &from, &to).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_settings(db: State<'_, Mutex<Connection>>) -> Result<std::collections::HashMap<String, String>, String> {
    let conn = db.lock().map_err(|e| e.to_string())?;
    settings::get_all_settings(&conn).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_setting(db: State<'_, Mutex<Connection>>, key: String, value: String) -> Result<(), String> {
    let conn = db.lock().map_err(|e| e.to_string())?;
    settings::set_setting(&conn, &key, &value).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn test_discord_rpc(db: State<'_, Mutex<Connection>>) -> Result<(), String> {
    let conn = db.lock().map_err(|e| e.to_string())?;
    let app_id = settings::get_setting(&conn, "discord_app_id").map_err(|e| e.to_string())?.unwrap_or_default();
    drop(conn);
    if app_id.is_empty() {
        return Err("No Discord App ID configured".to_string());
    }
    let mut rpc = RpcManager::new(&app_id);
    rpc.connect().map_err(|e| e)?;
    rpc.update_activity("Test", "MyPomodoro test", None).map_err(|e| e)?;
    std::thread::sleep(std::time::Duration::from_secs(3));
    rpc.clear_activity().map_err(|e| e)?;
    rpc.disconnect();
    Ok(())
}

#[tauri::command]
pub fn test_discord_dnd(db: State<'_, Mutex<Connection>>) -> Result<(), String> {
    let conn = db.lock().map_err(|e| e.to_string())?;
    let token = settings::get_setting(&conn, "discord_token").map_err(|e| e.to_string())?.unwrap_or_default();
    drop(conn);
    if token.is_empty() {
        return Err("No Discord token configured".to_string());
    }
    let mut dnd = DndManager::new(&token);
    dnd.save_current_status().map_err(|e| e)?;
    dnd.set_dnd().map_err(|e| e)?;
    std::thread::sleep(std::time::Duration::from_secs(3));
    dnd.restore_status().map_err(|e| e)?;
    Ok(())
}
```

- [ ] **Step 8: Create minimal index.html**

Create `src/index.html`:

```html
<!DOCTYPE html>
<html lang="es">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>MyPomodoro</title>
    <link rel="stylesheet" href="styles/main.css">
    <link rel="stylesheet" href="styles/timer.css">
    <link rel="stylesheet" href="styles/profiles.css">
    <link rel="stylesheet" href="styles/stats.css">
    <script src="https://cdn.jsdelivr.net/npm/chart.js@4.4.1/dist/chart.umd.min.js"></script>
</head>
<body class="dark">
    <div id="app">
        <header>
            <h1>MyPomodoro</h1>
            <button id="theme-toggle" class="icon-btn">🌙</button>
        </header>

        <nav id="nav-tabs">
            <button class="tab active" data-view="timer">Timer</button>
            <button class="tab" data-view="profiles">Perfiles</button>
            <button class="tab" data-view="stats">Estadísticas</button>
            <button class="tab" data-view="settings">Ajustes</button>
        </nav>

        <!-- Timer View -->
        <div id="view-timer" class="view active">
            <div class="timer-display">
                <div class="phase-label" id="phase-label">Listo</div>
                <div class="timer-circle">
                    <svg class="progress-ring" width="280" height="280">
                        <circle class="progress-ring-bg" cx="140" cy="140" r="130" stroke-width="8" fill="none" />
                        <circle class="progress-ring-fill" cx="140" cy="140" r="130" stroke-width="8" fill="none" />
                    </svg>
                    <div class="timer-text" id="timer-text">25:00</div>
                </div>
                <div class="cycle-dots" id="cycle-dots"></div>
                <div class="profile-badge" id="profile-badge">Clásico</div>
            </div>
            <div class="timer-controls">
                <input type="text" id="label-input" placeholder="Etiqueta (opcional)" class="label-input" />
                <div class="control-buttons">
                    <button id="btn-start" class="btn btn-primary">Iniciar</button>
                    <button id="btn-pause" class="btn btn-secondary" disabled>Pausar</button>
                    <button id="btn-skip" class="btn btn-secondary" disabled>Saltar</button>
                    <button id="btn-stop" class="btn btn-danger" disabled>Detener</button>
                </div>
            </div>
        </div>

        <!-- Profiles View -->
        <div id="view-profiles" class="view">
            <div class="profiles-header">
                <h2>Perfiles</h2>
                <button id="btn-new-profile" class="btn btn-primary">+ Nuevo</button>
            </div>
            <div id="profiles-list" class="profiles-list"></div>
            <div id="profile-editor" class="profile-editor hidden">
                <h3 id="editor-title">Nuevo Perfil</h3>
                <input type="hidden" id="profile-id">
                <label>Nombre</label>
                <input type="text" id="profile-name" class="input">
                <label>Minutos de trabajo</label>
                <input type="number" id="profile-work" class="input" min="1" max="180">
                <label>Descanso corto (min)</label>
                <input type="number" id="profile-short-break" class="input" min="1" max="60">
                <label>Descanso largo (min)</label>
                <input type="number" id="profile-long-break" class="input" min="1" max="120">
                <label>Ciclos hasta descanso largo</label>
                <input type="number" id="profile-cycles" class="input" min="1" max="10">
                <div class="editor-buttons">
                    <button id="btn-save-profile" class="btn btn-primary">Guardar</button>
                    <button id="btn-cancel-profile" class="btn btn-secondary">Cancelar</button>
                </div>
            </div>
        </div>

        <!-- Stats View -->
        <div id="view-stats" class="view">
            <div class="stats-header">
                <h2>Estadísticas</h2>
                <div class="date-range">
                    <input type="date" id="stats-from" class="input">
                    <span>—</span>
                    <input type="date" id="stats-to" class="input">
                    <button id="btn-refresh-stats" class="btn btn-secondary">Actualizar</button>
                    <button id="btn-export-csv" class="btn btn-secondary">Exportar CSV</button>
                </div>
            </div>
            <div class="stats-summary">
                <div class="stat-card">
                    <div class="stat-value" id="stat-pomodoros">0</div>
                    <div class="stat-label">Pomodoros</div>
                </div>
                <div class="stat-card">
                    <div class="stat-value" id="stat-focus-time">0h</div>
                    <div class="stat-label">Tiempo de enfoque</div>
                </div>
                <div class="stat-card">
                    <div class="stat-value" id="stat-streak">0</div>
                    <div class="stat-label">Racha (días)</div>
                </div>
            </div>
            <div class="charts">
                <div class="chart-container">
                    <h3>Pomodoros por día</h3>
                    <canvas id="chart-by-day"></canvas>
                </div>
                <div class="chart-container">
                    <h3>Tiempo por etiqueta</h3>
                    <canvas id="chart-by-label"></canvas>
                </div>
            </div>
        </div>

        <!-- Settings View -->
        <div id="view-settings" class="view">
            <h2>Ajustes</h2>
            <div class="settings-group">
                <h3>Discord</h3>
                <label>Application ID</label>
                <input type="text" id="setting-discord-app-id" class="input" placeholder="Discord Application ID">
                <label>Token de usuario</label>
                <input type="password" id="setting-discord-token" class="input" placeholder="Discord user token">
                <div class="settings-buttons">
                    <button id="btn-test-rpc" class="btn btn-secondary">Probar Rich Presence</button>
                    <button id="btn-test-dnd" class="btn btn-secondary">Probar No Molestar</button>
                </div>
            </div>
            <div class="settings-group">
                <h3>Notificaciones</h3>
                <label class="checkbox-label">
                    <input type="checkbox" id="setting-sound"> Sonidos al cambiar de fase
                </label>
                <label class="checkbox-label">
                    <input type="checkbox" id="setting-notifications"> Notificaciones del sistema
                </label>
            </div>
            <div class="settings-group">
                <h3>Apariencia</h3>
                <label>Tema</label>
                <select id="setting-theme" class="input">
                    <option value="dark">Oscuro</option>
                    <option value="light">Claro</option>
                </select>
            </div>
            <div class="settings-group">
                <h3>Comportamiento</h3>
                <label class="checkbox-label">
                    <input type="checkbox" id="setting-minimize-tray"> Minimizar a la bandeja al cerrar
                </label>
            </div>
            <button id="btn-save-settings" class="btn btn-primary">Guardar ajustes</button>
        </div>
    </div>

    <script src="js/app.js"></script>
    <script src="js/timer.js"></script>
    <script src="js/profiles.js"></script>
    <script src="js/stats.js"></script>
    <script src="js/settings.js"></script>
</body>
</html>
```

- [ ] **Step 9: Create main.css**

Create `src/styles/main.css`:

```css
:root {
    /* Dark theme (default) */
    --bg-primary: #1a1a2e;
    --bg-secondary: #16213e;
    --bg-card: #0f3460;
    --text-primary: #e0e0e0;
    --text-secondary: #a0a0a0;
    --accent: #e94560;
    --accent-hover: #ff6b81;
    --success: #4ecca3;
    --warning: #f0a500;
    --danger: #e94560;
    --border: #2a2a4a;
    --shadow: rgba(0, 0, 0, 0.3);
}

body.light {
    --bg-primary: #f5f5f5;
    --bg-secondary: #ffffff;
    --bg-card: #e8e8e8;
    --text-primary: #1a1a1a;
    --text-secondary: #555555;
    --accent: #e94560;
    --accent-hover: #d63851;
    --success: #4ecca3;
    --warning: #f0a500;
    --danger: #e94560;
    --border: #d0d0d0;
    --shadow: rgba(0, 0, 0, 0.1);
}

* {
    margin: 0;
    padding: 0;
    box-sizing: border-box;
}

body {
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
    background-color: var(--bg-primary);
    color: var(--text-primary);
    overflow-x: hidden;
    transition: background-color 0.3s, color 0.3s;
}

#app {
    display: flex;
    flex-direction: column;
    height: 100vh;
    max-width: 420px;
    margin: 0 auto;
}

header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 12px 16px;
    background-color: var(--bg-secondary);
}

header h1 {
    font-size: 1.3rem;
    font-weight: 600;
}

.icon-btn {
    background: none;
    border: none;
    font-size: 1.2rem;
    cursor: pointer;
    color: var(--text-primary);
    padding: 4px 8px;
    border-radius: 8px;
}

.icon-btn:hover {
    background-color: var(--bg-card);
}

#nav-tabs {
    display: flex;
    background-color: var(--bg-secondary);
    padding: 0 8px;
    gap: 4px;
}

.tab {
    flex: 1;
    padding: 10px 4px;
    border: none;
    background: none;
    color: var(--text-secondary);
    cursor: pointer;
    font-size: 0.85rem;
    border-bottom: 2px solid transparent;
    transition: color 0.2s, border-color 0.2s;
}

.tab:hover {
    color: var(--text-primary);
}

.tab.active {
    color: var(--accent);
    border-bottom-color: var(--accent);
}

.view {
    display: none;
    flex: 1;
    overflow-y: auto;
    padding: 16px;
}

.view.active {
    display: flex;
    flex-direction: column;
}

.btn {
    padding: 10px 20px;
    border: none;
    border-radius: 8px;
    cursor: pointer;
    font-size: 0.9rem;
    font-weight: 500;
    transition: opacity 0.2s, transform 0.1s;
}

.btn:disabled {
    opacity: 0.4;
    cursor: not-allowed;
}

.btn:active:not(:disabled) {
    transform: scale(0.97);
}

.btn-primary {
    background-color: var(--accent);
    color: white;
}

.btn-primary:hover:not(:disabled) {
    background-color: var(--accent-hover);
}

.btn-secondary {
    background-color: var(--bg-card);
    color: var(--text-primary);
}

.btn-secondary:hover:not(:disabled) {
    opacity: 0.85;
}

.btn-danger {
    background-color: var(--danger);
    color: white;
}

.input {
    width: 100%;
    padding: 8px 12px;
    border: 1px solid var(--border);
    border-radius: 8px;
    background-color: var(--bg-secondary);
    color: var(--text-primary);
    font-size: 0.9rem;
    margin-bottom: 12px;
}

.input:focus {
    outline: none;
    border-color: var(--accent);
}

label {
    display: block;
    font-size: 0.85rem;
    color: var(--text-secondary);
    margin-bottom: 4px;
}

.hidden {
    display: none !important;
}

h2 {
    font-size: 1.2rem;
    margin-bottom: 16px;
}

h3 {
    font-size: 1rem;
    margin-bottom: 12px;
    color: var(--text-secondary);
}

.checkbox-label {
    display: flex;
    align-items: center;
    gap: 8px;
    cursor: pointer;
    margin-bottom: 12px;
}

.checkbox-label input {
    width: 18px;
    height: 18px;
    cursor: pointer;
}

select.input {
    cursor: pointer;
}
```

- [ ] **Step 10: Create timer.css**

Create `src/styles/timer.css`:

```css
.timer-display {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    flex: 1;
    gap: 16px;
}

.phase-label {
    font-size: 1rem;
    color: var(--text-secondary);
    text-transform: uppercase;
    letter-spacing: 2px;
    font-weight: 500;
}

.timer-circle {
    position: relative;
    width: 280px;
    height: 280px;
    display: flex;
    align-items: center;
    justify-content: center;
}

.progress-ring {
    transform: rotate(-90deg);
}

.progress-ring-bg {
    stroke: var(--border);
}

.progress-ring-fill {
    stroke: var(--accent);
    stroke-linecap: round;
    stroke-dasharray: 816.8;
    stroke-dashoffset: 816.8;
    transition: stroke-dashoffset 1s linear, stroke 0.3s;
}

.phase-break .progress-ring-fill {
    stroke: var(--success);
}

.timer-text {
    position: absolute;
    font-size: 3rem;
    font-weight: 700;
    font-variant-numeric: tabular-nums;
}

.cycle-dots {
    display: flex;
    gap: 8px;
}

.cycle-dot {
    width: 12px;
    height: 12px;
    border-radius: 50%;
    background-color: var(--border);
    transition: background-color 0.3s;
}

.cycle-dot.completed {
    background-color: var(--accent);
}

.profile-badge {
    font-size: 0.8rem;
    color: var(--text-secondary);
    background-color: var(--bg-card);
    padding: 4px 12px;
    border-radius: 12px;
}

.timer-controls {
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding-bottom: 16px;
}

.label-input {
    width: 100%;
    padding: 8px 12px;
    border: 1px solid var(--border);
    border-radius: 8px;
    background-color: var(--bg-secondary);
    color: var(--text-primary);
    font-size: 0.9rem;
    text-align: center;
}

.label-input:focus {
    outline: none;
    border-color: var(--accent);
}

.control-buttons {
    display: flex;
    gap: 8px;
    justify-content: center;
    flex-wrap: wrap;
}

.control-buttons .btn {
    flex: 1;
    min-width: 70px;
}
```

- [ ] **Step 11: Create profiles.css**

Create `src/styles/profiles.css`:

```css
.profiles-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 16px;
}

.profiles-list {
    display: flex;
    flex-direction: column;
    gap: 8px;
}

.profile-card {
    background-color: var(--bg-card);
    border-radius: 12px;
    padding: 16px;
    display: flex;
    justify-content: space-between;
    align-items: center;
    border: 2px solid transparent;
    transition: border-color 0.2s;
}

.profile-card.active {
    border-color: var(--accent);
}

.profile-card-info {
    flex: 1;
}

.profile-card-name {
    font-size: 1rem;
    font-weight: 600;
    margin-bottom: 4px;
}

.profile-card-details {
    font-size: 0.8rem;
    color: var(--text-secondary);
}

.profile-card-actions {
    display: flex;
    gap: 4px;
}

.profile-card-actions .icon-btn {
    font-size: 0.9rem;
    padding: 4px 8px;
}

.profile-editor {
    background-color: var(--bg-card);
    border-radius: 12px;
    padding: 16px;
    margin-top: 16px;
}

.editor-buttons {
    display: flex;
    gap: 8px;
    margin-top: 8px;
}

.editor-buttons .btn {
    flex: 1;
}
```

- [ ] **Step 12: Create stats.css**

Create `src/styles/stats.css`:

```css
.stats-header {
    margin-bottom: 16px;
}

.date-range {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
    margin-top: 8px;
}

.date-range .input {
    width: auto;
    min-width: 130px;
    margin-bottom: 0;
}

.stats-summary {
    display: flex;
    gap: 12px;
    margin-bottom: 24px;
}

.stat-card {
    flex: 1;
    background-color: var(--bg-card);
    border-radius: 12px;
    padding: 16px;
    text-align: center;
}

.stat-value {
    font-size: 1.8rem;
    font-weight: 700;
    color: var(--accent);
}

.stat-label {
    font-size: 0.75rem;
    color: var(--text-secondary);
    margin-top: 4px;
}

.charts {
    display: flex;
    flex-direction: column;
    gap: 24px;
}

.chart-container {
    background-color: var(--bg-card);
    border-radius: 12px;
    padding: 16px;
}

.chart-container h3 {
    margin-bottom: 12px;
}

.chart-container canvas {
    max-height: 200px;
}
```

- [ ] **Step 13: Create app.js**

Create `src/js/app.js`:

```javascript
const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

// View routing
document.addEventListener('DOMContentLoaded', () => {
    const tabs = document.querySelectorAll('.tab');
    const views = document.querySelectorAll('.view');

    tabs.forEach(tab => {
        tab.addEventListener('click', () => {
            const targetView = tab.dataset.view;
            tabs.forEach(t => t.classList.remove('active'));
            views.forEach(v => v.classList.remove('active'));
            tab.classList.add('active');
            document.getElementById(`view-${targetView}`).classList.add('active');

            if (targetView === 'stats') {
                window.loadStats();
            } else if (targetView === 'profiles') {
                window.loadProfiles();
            } else if (targetView === 'settings') {
                window.loadSettings();
            }
        });
    });

    // Theme toggle
    const themeToggle = document.getElementById('theme-toggle');
    themeToggle.addEventListener('click', () => {
        document.body.classList.toggle('light');
        const isLight = document.body.classList.contains('light');
        themeToggle.textContent = isLight ? '🌙' : '☀️';
        invoke('update_setting', { key: 'theme', value: isLight ? 'light' : 'dark' });
    });

    // Load saved theme
    invoke('get_settings').then(settings => {
        if (settings.theme === 'light') {
            document.body.classList.add('light');
            themeToggle.textContent = '🌙';
        }
    });
});
```

- [ ] **Step 14: Create timer.js**

Create `src/js/timer.js`:

```javascript
const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

let timerState = {
    seconds_left: 0,
    total_seconds: 0,
    phase: 'Idle',
    cycle: 0,
    total_cycles: 4,
};

// DOM elements
const timerText = document.getElementById('timer-text');
const phaseLabel = document.getElementById('phase-label');
const progressFill = document.querySelector('.progress-ring-fill');
const cycleDots = document.getElementById('cycle-dots');
const profileBadge = document.getElementById('profile-badge');
const labelInput = document.getElementById('label-input');
const btnStart = document.getElementById('btn-start');
const btnPause = document.getElementById('btn-pause');
const btnSkip = document.getElementById('btn-skip');
const btnStop = document.getElementById('btn-stop');

const RING_CIRCUMFERENCE = 2 * Math.PI * 130;

function formatTime(seconds) {
    const mins = Math.floor(seconds / 60);
    const secs = seconds % 60;
    return `${String(mins).padStart(2, '0')}:${String(secs).padStart(2, '0')}`;
}

function updateTimerDisplay(payload) {
    timerText.textContent = formatTime(payload.seconds_left);
    const progress = payload.total_seconds > 0 ? payload.seconds_left / payload.total_seconds : 0;
    const offset = RING_CIRCUMFERENCE * (1 - progress);
    progressFill.style.strokeDashoffset = offset;

    const phaseMap = {
        'Working': 'Trabajo',
        'ShortBreak': 'Descanso corto',
        'LongBreak': 'Descanso largo',
        'Idle': 'Listo',
        'Paused': 'Pausado',
    };
    phaseLabel.textContent = phaseMap[payload.phase] || payload.phase;

    // Update ring color based on phase
    const timerDisplay = document.querySelector('.timer-display');
    if (payload.phase === 'Working') {
        timerDisplay.classList.remove('phase-break');
    } else if (payload.phase === 'ShortBreak' || payload.phase === 'LongBreak') {
        timerDisplay.classList.add('phase-break');
    }

    // Update cycle dots
    cycleDots.innerHTML = '';
    for (let i = 0; i < payload.total_cycles; i++) {
        const dot = document.createElement('div');
        dot.className = 'cycle-dot';
        if (i < payload.cycle) {
            dot.classList.add('completed');
        }
        cycleDots.appendChild(dot);
    }
}

function setControlsState(state) {
    if (state === 'running') {
        btnStart.disabled = true;
        btnPause.disabled = false;
        btnSkip.disabled = false;
        btnStop.disabled = false;
    } else if (state === 'paused') {
        btnStart.disabled = false;
        btnStart.textContent = 'Reanudar';
        btnPause.disabled = true;
        btnSkip.disabled = false;
        btnStop.disabled = false;
    } else if (state === 'idle') {
        btnStart.disabled = false;
        btnStart.textContent = 'Iniciar';
        btnPause.disabled = true;
        btnSkip.disabled = true;
        btnStop.disabled = true;
    }
}

// Event listeners
btnStart.addEventListener('click', async () => {
    const label = labelInput.value.trim() || null;
    await invoke('start_timer', { label });
    setControlsState('running');
});

btnPause.addEventListener('click', async () => {
    await invoke('pause_timer');
    setControlsState('paused');
});

btnSkip.addEventListener('click', async () => {
    await invoke('skip_phase');
});

btnStop.addEventListener('click', async () => {
    await invoke('stop_timer');
    setControlsState('idle');
    timerText.textContent = '25:00';
    phaseLabel.textContent = 'Listo';
    progressFill.style.strokeDashoffset = RING_CIRCUMFERENCE;
});

// Tauri event listeners
listen('timer_tick', (event) => {
    timerState = event.payload;
    updateTimerDisplay(event.payload);
});

listen('phase_change', (event) => {
    const { new_phase, previous_phase } = event.payload;
    if (new_phase === 'ShortBreak' || new_phase === 'LongBreak') {
        if (previous_phase === 'Working') {
            // Session completed
        }
    }
});

listen('cycle_complete', (event) => {
    console.log(`Ciclo ${event.payload.cycle}/${event.payload.total_cycles} completado`);
});

listen('timer_finished', (event) => {
    setControlsState('idle');
    timerText.textContent = '25:00';
    phaseLabel.textContent = 'Completado!';
    progressFill.style.strokeDashoffset = RING_CIRCUMFERENCE;
});

// Load active profile on startup
async function loadActiveProfile() {
    const profile = await invoke('get_active_profile');
    if (profile) {
        profileBadge.textContent = profile.name;
        timerText.textContent = formatTime(profile.work_minutes * 60);
        timerState.total_seconds = profile.work_minutes * 60;
        timerState.total_cycles = profile.cycles_until_long_break;
    }
}

document.addEventListener('DOMContentLoaded', loadActiveProfile);

// Export for other modules
window.timerState = timerState;
window.loadActiveProfile = loadActiveProfile;
```

- [ ] **Step 15: Create profiles.js**

Create `src/js/profiles.js`:

```javascript
const { invoke } = window.__TAURI__.core;

const profilesList = document.getElementById('profiles-list');
const profileEditor = document.getElementById('profile-editor');
const btnNewProfile = document.getElementById('btn-new-profile');
const btnSaveProfile = document.getElementById('btn-save-profile');
const btnCancelProfile = document.getElementById('btn-cancel-profile');
const editorTitle = document.getElementById('editor-title');

async function loadProfiles() {
    const profiles = await invoke('get_profiles');
    profilesList.innerHTML = '';

    profiles.forEach(profile => {
        const card = document.createElement('div');
        card.className = 'profile-card' + (profile.is_active ? ' active' : '');

        card.innerHTML = `
            <div class="profile-card-info">
                <div class="profile-card-name">${profile.name}</div>
                <div class="profile-card-details">
                    ${profile.work_minutes} / ${profile.short_break_minutes} / ${profile.long_break_minutes} min · ${profile.cycles_until_long_break} ciclos
                </div>
            </div>
            <div class="profile-card-actions">
                ${!profile.is_active ? `<button class="icon-btn" data-action="activate" data-id="${profile.id}">✓</button>` : ''}
                ${!profile.is_predefined ? `<button class="icon-btn" data-action="edit" data-id="${profile.id}">✎</button>` : ''}
                ${!profile.is_predefined ? `<button class="icon-btn" data-action="delete" data-id="${profile.id}">🗑</button>` : ''}
            </div>
        `;

        profilesList.appendChild(card);
    });

    // Attach event listeners
    profilesList.querySelectorAll('.icon-btn').forEach(btn => {
        btn.addEventListener('click', async () => {
            const action = btn.dataset.action;
            const id = parseInt(btn.dataset.id);
            if (action === 'activate') {
                await invoke('set_active_profile', { id });
                await loadProfiles();
                await window.loadActiveProfile();
            } else if (action === 'edit') {
                const profiles = await invoke('get_profiles');
                const profile = profiles.find(p => p.id === id);
                if (profile) showEditor(profile);
            } else if (action === 'delete') {
                await invoke('delete_profile', { id });
                await loadProfiles();
            }
        });
    });
}

function showEditor(profile = null) {
    profileEditor.classList.remove('hidden');
    if (profile) {
        editorTitle.textContent = 'Editar Perfil';
        document.getElementById('profile-id').value = profile.id || '';
        document.getElementById('profile-name').value = profile.name || '';
        document.getElementById('profile-work').value = profile.work_minutes || 25;
        document.getElementById('profile-short-break').value = profile.short_break_minutes || 5;
        document.getElementById('profile-long-break').value = profile.long_break_minutes || 15;
        document.getElementById('profile-cycles').value = profile.cycles_until_long_break || 4;
    } else {
        editorTitle.textContent = 'Nuevo Perfil';
        document.getElementById('profile-id').value = '';
        document.getElementById('profile-name').value = '';
        document.getElementById('profile-work').value = 25;
        document.getElementById('profile-short-break').value = 5;
        document.getElementById('profile-long-break').value = 15;
        document.getElementById('profile-cycles').value = 4;
    }
}

function hideEditor() {
    profileEditor.classList.add('hidden');
}

btnNewProfile.addEventListener('click', () => showEditor());

btnCancelProfile.addEventListener('click', hideEditor);

btnSaveProfile.addEventListener('click', async () => {
    const id = document.getElementById('profile-id').value;
    const profile = {
        id: id ? parseInt(id) : null,
        name: document.getElementById('profile-name').value,
        work_minutes: parseInt(document.getElementById('profile-work').value),
        short_break_minutes: parseInt(document.getElementById('profile-short-break').value),
        long_break_minutes: parseInt(document.getElementById('profile-long-break').value),
        cycles_until_long_break: parseInt(document.getElementById('profile-cycles').value),
        is_predefined: false,
        is_active: false,
    };
    await invoke('save_profile', { profile });
    hideEditor();
    await loadProfiles();
});

window.loadProfiles = loadProfiles;
```

- [ ] **Step 16: Create stats.js**

Create `src/js/stats.js`:

```javascript
const { invoke } = window.__TAURI__.core;

let chartByDay = null;
let chartByLabel = null;

async function loadStats() {
    const today = new Date();
    const thirtyDaysAgo = new Date();
    thirtyDaysAgo.setDate(today.getDate() - 30);

    const from = thirtyDaysAgo.toISOString().split('T')[0] + 'T00:00:00';
    const to = today.toISOString().split('T')[0] + 'T23:59:59';

    document.getElementById('stats-from').value = thirtyDaysAgo.toISOString().split('T')[0];
    document.getElementById('stats-to').value = today.toISOString().split('T')[0];

    await refreshStats(from, to);
}

async function refreshStats(from, to) {
    if (!from) {
        from = document.getElementById('stats-from').value + 'T00:00:00';
        to = document.getElementById('stats-to').value + 'T23:59:59';
    }

    const stats = await invoke('get_stats', { from, to });

    // Summary
    document.getElementById('stat-pomodoros').textContent = stats.completed_pomodoros;
    const hours = (stats.total_focus_seconds / 3600).toFixed(1);
    document.getElementById('stat-focus-time').textContent = `${hours}h`;

    // Streak calculation
    const days = Object.keys(stats.by_day).sort();
    let streak = 0;
    const todayStr = new Date().toISOString().split('T')[0];
    let checkDay = todayStr;
    for (let i = 0; i < days.length; i++) {
        if (stats.by_day[checkDay] && stats.by_day[checkDay] > 0) {
            streak++;
            const d = new Date(checkDay);
            d.setDate(d.getDate() - 1);
            checkDay = d.toISOString().split('T')[0];
        } else {
            break;
        }
    }
    document.getElementById('stat-streak').textContent = streak;

    // Chart: pomodoros by day
    const dayLabels = Object.keys(stats.by_day).sort();
    const dayData = dayLabels.map(d => stats.by_day[d]);

    if (chartByDay) chartByDay.destroy();
    chartByDay = new Chart(document.getElementById('chart-by-day'), {
        type: 'bar',
        data: {
            labels: dayLabels.map(d => d.split('-').slice(1).join('/')),
            datasets: [{
                label: 'Pomodoros',
                data: dayData,
                backgroundColor: '#e94560',
            }]
        },
        options: {
            responsive: true,
            plugins: { legend: { display: false } },
            scales: {
                y: { beginAtZero: true, ticks: { precision: 0 } }
            }
        }
    });

    // Chart: time by label
    const labelLabels = Object.keys(stats.by_label);
    const labelData = labelLabels.map(l => (stats.by_label[l] / 3600).toFixed(1));

    if (chartByLabel) chartByLabel.destroy();
    chartByLabel = new Chart(document.getElementById('chart-by-label'), {
        type: 'pie',
        data: {
            labels: labelLabels,
            datasets: [{
                data: labelData,
                backgroundColor: ['#e94560', '#4ecca3', '#f0a500', '#7b2cbf', '#3a86ff', '#ff006e'],
            }]
        },
        options: {
            responsive: true,
            plugins: { legend: { position: 'bottom' } }
        }
    });
}

document.getElementById('btn-refresh-stats').addEventListener('click', () => refreshStats());

document.getElementById('btn-export-csv').addEventListener('click', async () => {
    const from = document.getElementById('stats-from').value + 'T00:00:00';
    const to = document.getElementById('stats-to').value + 'T23:59:59';
    const csv = await invoke('export_csv', { from, to });
    const blob = new Blob([csv], { type: 'text/csv' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = 'mypomodoro-stats.csv';
    a.click();
    URL.revokeObjectURL(url);
});

window.loadStats = loadStats;
```

- [ ] **Step 17: Create settings.js**

Create `src/js/settings.js`:

```javascript
const { invoke } = window.__TAURI__.core;

async function loadSettings() {
    const settings = await invoke('get_settings');

    document.getElementById('setting-discord-app-id').value = settings.discord_app_id || '';
    document.getElementById('setting-discord-token').value = settings.discord_token || '';
    document.getElementById('setting-sound').checked = settings.sound_enabled === 'true';
    document.getElementById('setting-notifications').checked = settings.notifications_enabled === 'true';
    document.getElementById('setting-theme').value = settings.theme || 'dark';
    document.getElementById('setting-minimize-tray').checked = settings.minimize_to_tray === 'true';
}

document.getElementById('btn-save-settings').addEventListener('click', async () => {
    const settings = {
        discord_app_id: document.getElementById('setting-discord-app-id').value,
        discord_token: document.getElementById('setting-discord-token').value,
        sound_enabled: document.getElementById('setting-sound').checked.toString(),
        notifications_enabled: document.getElementById('setting-notifications').checked.toString(),
        theme: document.getElementById('setting-theme').value,
        minimize_to_tray: document.getElementById('setting-minimize-tray').checked.toString(),
    };

    for (const [key, value] of Object.entries(settings)) {
        await invoke('update_setting', { key, value });
    }

    // Apply theme
    if (settings.theme === 'light') {
        document.body.classList.add('light');
    } else {
        document.body.classList.remove('light');
    }
});

document.getElementById('btn-test-rpc').addEventListener('click', async () => {
    try {
        await invoke('test_discord_rpc');
        alert('Rich Presence funcionando!');
    } catch (e) {
        alert('Error: ' + e);
    }
});

document.getElementById('btn-test-dnd').addEventListener('click', async () => {
    try {
        await invoke('test_discord_dnd');
        alert('DND funcionando! Tu estado debería haber cambiado a No Molestar por 3 segundos.');
    } catch (e) {
        alert('Error: ' + e);
    }
});

window.loadSettings = loadSettings;
```

- [ ] **Step 18: Build and verify compilation**

Run:
```bash
cd /home/joel/Escritorio/MyPomodoro
cargo tauri build --debug
```

Expected: Compiles successfully. May have warnings but no errors.

If there are compilation errors, fix them before proceeding.

- [ ] **Step 19: Run the app and verify basic UI**

Run:
```bash
cd /home/joel/Escritorio/MyPomodoro
cargo tauri dev
```

Expected: App window opens showing the timer view with "25:00" and "Listo". Navigation tabs work. Settings view loads. Profiles view shows 3 predefined profiles.

- [ ] **Step 20: Initialize git and commit**

Run:
```bash
cd /home/joel/Escritorio/MyPomodoro
git init
echo "target/" > .gitignore
echo "src-tauri/target/" >> .gitignore
git add .
git commit -m "feat: initial MyPomodoro app with timer, profiles, stats, Discord integration, and tray"
```

---

## Task 2: Wire Timer Thread to Tauri Events

**Files:**
- Modify: `src-tauri/src/lib.rs`
- Modify: `src-tauri/src/timer/mod.rs`

The timer thread from Task 1 needs to be started in the Tauri setup and the TimerState needs to be managed by Tauri.

- [ ] **Step 1: Update lib.rs to start timer thread and manage state**

In `src-tauri/src/lib.rs`, update the `.setup()` closure to add state management and thread start:

```rust
.setup(|app| {
    let app_data_dir = app.path().app_data_dir().expect("failed to get app data dir");
    std::fs::create_dir_all(&app_data_dir).expect("failed to create app data dir");
    let db_path = app_data_dir.join("mypomodoro.db");
    let db = storage::init_database(&db_path).expect("failed to init database");
    app.manage(std::sync::Mutex::new(db));

    // Initialize timer state
    let timer_state = std::sync::Arc::new(std::sync::Mutex::new(
        crate::timer::state::TimerState::default()
    ));
    app.manage(timer_state.clone());

    // Start timer thread
    crate::timer::start_timer_thread(app.handle().clone(), timer_state);

    // Initialize tray
    tray::create_tray(app)?;

    Ok(())
})
```

- [ ] **Step 2: Verify it compiles**

Run:
```bash
cd /home/joel/Escritorio/MyPomodoro
cargo tauri build --debug
```

Expected: Compiles successfully.

- [ ] **Step 3: Commit**

```bash
git add -A
git commit -m "feat: wire timer thread to Tauri events and state management"
```

---

## Task 3: Save Sessions to SQLite on Phase Complete

**Files:**
- Modify: `src-tauri/src/timer/mod.rs`
- Modify: `src-tauri/src/commands.rs`

When a work phase completes, save the session to SQLite.

- [ ] **Step 1: Update handle_phase_complete to save sessions**

In `src-tauri/src/timer/mod.rs`, update `handle_phase_complete` to save the completed work session:

```rust
fn handle_phase_complete(app: &AppHandle, state: &mut TimerState) {
    let prev_phase = state.phase.clone();

    // Save completed work session to DB
    if prev_phase == Phase::Working {
        let db_state = app.try_state::<std::sync::Mutex<rusqlite::Connection>>();
        if let Some(db_mutex) = db_state {
            if let Ok(conn) = db_mutex.lock() {
                let session = crate::storage::sessions::Session {
                    id: None,
                    start_time: chrono::Utc::now().format("%Y-%m-%dT%H:%M:%S").to_string(),
                    end_time: chrono::Utc::now().format("%Y-%m-%dT%H:%M:%S").to_string(),
                    duration_seconds: state.phase_duration_secs as i64,
                    session_type: "work".to_string(),
                    completed: true,
                    label: state.label.clone(),
                    profile_name: state.profile_name.clone(),
                };
                let _ = crate::storage::sessions::insert_session(&conn, &session);
            }
        }
    }

    let next_phase = state.next_phase();
    state.phase = next_phase.clone();
    state.phase_duration_secs = state.get_phase_duration(&next_phase);
    state.start_instant = Some(Instant::now());
    state.seconds_left = state.phase_duration_secs as i64;

    if prev_phase == Phase::Working {
        state.current_cycle += 1;
    }

    // Send notification
    let notif_state = app.try_state::<std::sync::Mutex<rusqlite::Connection>>();
    let sound_enabled = if let Some(db_mutex) = notif_state {
        if let Ok(conn) = db_mutex.lock() {
            crate::storage::settings::get_setting(&conn, "sound_enabled")
                .ok()
                .flatten()
                .unwrap_or("true".to_string()) == "true"
        } else {
            true
        }
    } else {
        true
    };

    let notif_enabled = if let Some(db_mutex) = app.try_state::<std::sync::Mutex<rusqlite::Connection>>() {
        if let Ok(conn) = db_mutex.lock() {
            crate::storage::settings::get_setting(&conn, "notifications_enabled")
                .ok()
                .flatten()
                .unwrap_or("true".to_string()) == "true"
        } else {
            true
        }
    } else {
        true
    };

    let (title, body) = match (&prev_phase, &next_phase) {
        (Phase::Working, Phase::ShortBreak) => ("Trabajo terminado", "Descanso corto - 5 min"),
        (Phase::Working, Phase::LongBreak) => ("Trabajo terminado", "Descanso largo - 15 min"),
        (Phase::ShortBreak, Phase::Working) => ("Descanso terminado", "A trabajar!"),
        (Phase::LongBreak, Phase::Working) => ("Descanso terminado", "A trabajar!"),
        _ => ("Fase cambiada", ""),
    };

    if notif_enabled {
        crate::notifications::send_notification(title, body);
    }
    if sound_enabled {
        crate::notifications::play_sound();
    }

    // Emit events
    let phase_payload = serde_json::json!({
        "new_phase": format!("{:?}", next_phase),
        "previous_phase": format!("{:?}", prev_phase),
        "cycle": state.current_cycle,
        "total_cycles": state.total_cycles,
    });
    app.emit("phase_change", phase_payload).ok();

    if prev_phase == Phase::Working {
        app.emit("cycle_complete", serde_json::json!({
            "cycle": state.current_cycle,
            "total_cycles": state.total_cycles,
        })).ok();
    }

    if state.current_cycle > state.total_cycles && next_phase == Phase::Idle {
        state.is_running = false;
        app.emit("timer_finished", serde_json::json!({
            "completed_cycles": state.current_cycle - 1,
        })).ok();
    }
}
```

- [ ] **Step 2: Update Discord on phase change**

Add Discord updates in `handle_phase_complete`. After setting the new phase, update Rich Presence:

```rust
    // Update Discord Rich Presence
    let db_state = app.try_state::<std::sync::Mutex<rusqlite::Connection>>();
    if let Some(db_mutex) = db_state {
        if let Ok(conn) = db_mutex.lock() {
            let app_id = crate::storage::settings::get_setting(&conn, "discord_app_id")
                .ok().flatten().unwrap_or_default();
            if !app_id.is_empty() {
                if let Some(rpc_state) = app.try_state::<std::sync::Mutex<crate::discord::rpc::RpcManager>>() {
                    if let Ok(rpc) = rpc_state.lock() {
                        let state_str = match &next_phase {
                            Phase::Working => "Trabajando",
                            Phase::ShortBreak => "Descanso corto",
                            Phase::LongBreak => "Descanso largo",
                            _ => return,
                        };
                        let details = match &next_phase {
                            Phase::Working => "Pomodoro en curso",
                            _ => "En descanso",
                        };
                        let end_ts = chrono::Utc::now().timestamp() + (state.phase_duration_secs as i64);
                        let _ = rpc.update_activity(state_str, details, Some(end_ts));
                    }
                }
            }

            // DND: restore on break, set on work
            let token = crate::storage::settings::get_setting(&conn, "discord_token")
                .ok().flatten().unwrap_or_default();
            if !token.is_empty() {
                if let Some(dnd_state) = app.try_state::<std::sync::Mutex<crate::discord::dnd::DndManager>>() {
                    if let Ok(dnd) = dnd_state.lock() {
                        match &next_phase {
                            Phase::ShortBreak | Phase::LongBreak => {
                                let _ = dnd.restore_status();
                            }
                            Phase::Working => {
                                let _ = dnd.set_dnd();
                            }
                            Phase::Idle => {
                                let _ = dnd.restore_status();
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
    }
```

- [ ] **Step 3: Build and verify**

Run:
```bash
cd /home/joel/Escritorio/MyPomodoro
cargo tauri build --debug
```

Expected: Compiles successfully.

- [ ] **Step 4: Commit**

```bash
git add -A
git commit -m "feat: save sessions to SQLite on phase complete, update Discord and notifications"
```

---

## Task 4: Create Tray Icons

**Files:**
- Create: `src-tauri/icons/tray-work.png`
- Create: `src-tauri/icons/tray-break.png`
- Create: `src-tauri/icons/tray-idle.png`
- Modify: `src-tauri/src/tray.rs`

- [ ] **Step 1: Generate simple tray icons**

Create three simple colored circle icons (red=work, green=break, gray=idle) using ImageMagick or download them. For now, use the default app icon for all states.

Run:
```bash
cd /home/joel/Escritorio/MyPomodoro/src-tauri/icons
# Create simple colored icons if ImageMagick is available
convert -size 32x32 xc:red -fill white -gravity center -draw "circle 16,16 16,2" tray-work.png 2>/dev/null || cp icon.png tray-work.png
convert -size 32x32 xc:green -fill white -gravity center -draw "circle 16,16 16,2" tray-break.png 2>/dev/null || cp icon.png tray-break.png
convert -size 32x32 xc:gray -fill white -gravity center -draw "circle 16,16 16,2" tray-idle.png 2>/dev/null || cp icon.png tray-idle.png
```

- [ ] **Step 2: Add tray icon update function**

Add to `src-tauri/src/tray.rs`:

```rust
use tauri::image::Image;

pub fn update_tray_icon(app: &tauri::AppHandle, phase: &str) {
    if let Some(tray) = app.tray_by_id("main-tray") {
        let icon_bytes = match phase {
            "Working" => include_bytes!("../icons/tray-work.png"),
            "ShortBreak" | "LongBreak" => include_bytes!("../icons/tray-break.png"),
            _ => include_bytes!("../icons/tray-idle.png"),
        };
        if let Ok(icon) = Image::from_bytes(icon_bytes) {
            let _ = tray.set_icon(Some(icon));
        }
        let tooltip = match phase {
            "Working" => "MyPomodoro - Trabajando",
            "ShortBreak" => "MyPomodoro - Descanso corto",
            "LongBreak" => "MyPomodoro - Descanso largo",
            _ => "MyPomodoro",
        };
        let _ = tray.set_tooltip(Some(tooltip));
    }
}
```

- [ ] **Step 3: Call update_tray_icon on phase changes**

In `src-tauri/src/timer/mod.rs`, inside `handle_phase_complete`, after emitting `phase_change` event, add:

```rust
crate::tray::update_tray_icon(app, &format!("{:?}", next_phase));
```

- [ ] **Step 4: Build and verify**

Run:
```bash
cd /home/joel/Escritorio/MyPomodoro
cargo tauri build --debug
```

- [ ] **Step 5: Commit**

```bash
git add -A
git commit -m "feat: dynamic tray icons based on timer phase"
```

---

## Task 5: Add Bell Sound Asset

**Files:**
- Create: `src/assets/sounds/bell.wav`

- [ ] **Step 1: Download or create a bell sound**

Run:
```bash
mkdir -p /home/joel/Escritorio/MyPomodoro/src/assets/sounds
# Download a free bell sound or generate a simple tone
# If ffmpeg is available, generate a simple bell tone:
ffmpeg -f lavfi -i "sine=frequency=880:duration=0.5" -ar 44100 /home/joel/Escritorio/MyPomodoro/src/assets/sounds/bell.wav 2>/dev/null || echo "Need to manually add bell.wav"
```

- [ ] **Step 2: Update notifications.rs to use bundled sound**

In `src-tauri/src/notifications.rs`, update `play_sound()`:

```rust
pub fn play_sound() {
    #[cfg(target_os = "linux")]
    {
        let sound_path = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.join("sounds/bell.wav")))
            .unwrap_or_else(|| std::path::PathBuf::from("sounds/bell.wav"));
        if sound_path.exists() {
            std::process::Command::new("aplay")
                .arg(&sound_path)
                .spawn()
                .ok();
        } else {
            // Fallback: try paplay or aplay with system sound
            std::process::Command::new("paplay")
                .arg("/usr/share/sounds/freedesktop/stereo/complete.oga")
                .spawn()
                .ok();
        }
    }
}
```

- [ ] **Step 3: Commit**

```bash
git add -A
git commit -m "feat: add bell sound for phase transitions"
```

---

## Task 6: Rust Unit Tests

**Files:**
- Modify: `src-tauri/src/timer/state.rs`
- Modify: `src-tauri/src/storage/sessions.rs`
- Modify: `src-tauri/src/storage/profiles.rs`

- [ ] **Step 1: Add timer state tests**

Add to `src-tauri/src/timer/state.rs`:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_state() {
        let state = TimerState::default();
        assert_eq!(state.phase, Phase::Idle);
        assert!(!state.is_running);
        assert_eq!(state.work_secs, 25 * 60);
        assert_eq!(state.short_break_secs, 5 * 60);
        assert_eq!(state.long_break_secs, 15 * 60);
        assert_eq!(state.total_cycles, 4);
    }

    #[test]
    fn test_next_phase_from_idle() {
        let state = TimerState::default();
        assert_eq!(state.next_phase(), Phase::Working);
    }

    #[test]
    fn test_next_phase_working_to_short_break() {
        let mut state = TimerState::default();
        state.phase = Phase::Working;
        state.current_cycle = 0;
        state.total_cycles = 4;
        assert_eq!(state.next_phase(), Phase::ShortBreak);
    }

    #[test]
    fn test_next_phase_working_to_long_break() {
        let mut state = TimerState::default();
        state.phase = Phase::Working;
        state.current_cycle = 3;
        state.total_cycles = 4;
        assert_eq!(state.next_phase(), Phase::LongBreak);
    }

    #[test]
    fn test_next_phase_short_break_to_working() {
        let mut state = TimerState::default();
        state.phase = Phase::ShortBreak;
        assert_eq!(state.next_phase(), Phase::Working);
    }

    #[test]
    fn test_next_phase_long_break_to_idle() {
        let mut state = TimerState::default();
        state.phase = Phase::LongBreak;
        assert_eq!(state.next_phase(), Phase::Idle);
    }

    #[test]
    fn test_get_phase_duration() {
        let state = TimerState::default();
        assert_eq!(state.get_phase_duration(&Phase::Working), 25 * 60);
        assert_eq!(state.get_phase_duration(&Phase::ShortBreak), 5 * 60);
        assert_eq!(state.get_phase_duration(&Phase::LongBreak), 15 * 60);
        assert_eq!(state.get_phase_duration(&Phase::Idle), 0);
    }
}
```

- [ ] **Step 2: Add storage tests**

Add to `src-tauri/src/storage/mod.rs`:

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::Connection;

    fn setup_test_db() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS sessions (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                start_time TEXT NOT NULL,
                end_time TEXT NOT NULL,
                duration_seconds INTEGER NOT NULL,
                session_type TEXT NOT NULL,
                completed INTEGER NOT NULL DEFAULT 0,
                label TEXT,
                profile_name TEXT
            );
            CREATE TABLE IF NOT EXISTS profiles (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL UNIQUE,
                work_minutes INTEGER NOT NULL,
                short_break_minutes INTEGER NOT NULL,
                long_break_minutes INTEGER NOT NULL,
                cycles_until_long_break INTEGER NOT NULL,
                is_predefined INTEGER NOT NULL DEFAULT 0,
                is_active INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE IF NOT EXISTS settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );"
        ).unwrap();
        conn
    }

    #[test]
    fn test_insert_and_get_session() {
        let conn = setup_test_db();
        let session = sessions::Session {
            id: None,
            start_time: "2026-07-10T10:00:00".to_string(),
            end_time: "2026-07-10T10:25:00".to_string(),
            duration_seconds: 1500,
            session_type: "work".to_string(),
            completed: true,
            label: Some("Estudio".to_string()),
            profile_name: Some("Clásico".to_string()),
        };
        let id = sessions::insert_session(&conn, &session).unwrap();
        assert!(id > 0);

        let result = sessions::get_sessions_in_range(&conn, "2026-07-10T00:00:00", "2026-07-10T23:59:59").unwrap();
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].duration_seconds, 1500);
        assert_eq!(result[0].session_type, "work");
        assert!(result[0].completed);
        assert_eq!(result[0].label.as_deref(), Some("Estudio"));
    }

    #[test]
    fn test_profile_crud() {
        let conn = setup_test_db();
        let profile = profiles::Profile {
            id: None,
            name: "Test Profile".to_string(),
            work_minutes: 30,
            short_break_minutes: 5,
            long_break_minutes: 20,
            cycles_until_long_break: 4,
            is_predefined: false,
            is_active: false,
        };
        let id = profiles::insert_profile(&conn, &profile).unwrap();
        assert!(id > 0);

        let all = profiles::get_all_profiles(&conn).unwrap();
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].name, "Test Profile");

        profiles::set_active_profile(&conn, id).unwrap();
        let active = profiles::get_active_profile(&conn).unwrap().unwrap();
        assert_eq!(active.name, "Test Profile");

        profiles::delete_profile(&conn, id).unwrap();
        let all_after = profiles::get_all_profiles(&conn).unwrap();
        assert_eq!(all_after.len(), 0);
    }

    #[test]
    fn test_settings_crud() {
        let conn = setup_test_db();
        settings::set_setting(&conn, "test_key", "test_value").unwrap();
        let val = settings::get_setting(&conn, "test_key").unwrap();
        assert_eq!(val, Some("test_value".to_string()));

        settings::set_setting(&conn, "test_key", "updated_value").unwrap();
        let val2 = settings::get_setting(&conn, "test_key").unwrap();
        assert_eq!(val2, Some("updated_value".to_string()));

        let all = settings::get_all_settings(&conn).unwrap();
        assert_eq!(all.get("test_key"), Some(&"updated_value".to_string()));
    }

    #[test]
    fn test_export_csv() {
        let conn = setup_test_db();
        let session = sessions::Session {
            id: None,
            start_time: "2026-07-10T10:00:00".to_string(),
            end_time: "2026-07-10T10:25:00".to_string(),
            duration_seconds: 1500,
            session_type: "work".to_string(),
            completed: true,
            label: Some("Estudio".to_string()),
            profile_name: Some("Clásico".to_string()),
        };
        sessions::insert_session(&conn, &session).unwrap();

        let csv = sessions::export_sessions_csv(&conn, "2026-07-10T00:00:00", "2026-07-10T23:59:59").unwrap();
        assert!(csv.contains("start_time"));
        assert!(csv.contains("Estudio"));
        assert!(csv.contains("1500"));
    }
}
```

- [ ] **Step 3: Run tests**

Run:
```bash
cd /home/joel/Escritorio/MyPomodoro/src-tauri
cargo test
```

Expected: All tests pass.

- [ ] **Step 4: Commit**

```bash
git add -A
git commit -m "test: add unit tests for timer state machine and SQLite storage"
```

---

## Task 7: Final Integration Verification

- [ ] **Step 1: Run full build**

```bash
cd /home/joel/Escritorio/MyPomodoro
cargo tauri build --debug
```

- [ ] **Step 2: Run app and test full flow**

```bash
cd /home/joel/Escritorio/MyPomodoro
cargo tauri dev
```

Test manually:
1. App opens, shows timer "25:00" with "Listo"
2. Click "Iniciar" — timer starts counting down
3. Navigate to "Perfiles" — see 3 predefined profiles
4. Create a custom profile, set it active
5. Navigate to "Estadísticas" — see empty charts
6. Navigate to "Ajustes" — configure Discord App ID and token
7. Test Rich Presence and DND buttons
8. Close window — app minimizes to tray
9. Click tray icon — window reappears
10. Timer still running

- [ ] **Step 3: Run all tests**

```bash
cd /home/joel/Escritorio/MyPomodoro/src-tauri
cargo test
```

Expected: All tests pass.

- [ ] **Step 4: Final commit**

```bash
git add -A
git commit -m "feat: MyPomodoro v0.1.0 - complete pomodoro timer with Discord integration"
```