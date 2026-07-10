# MyPomodoro - Design Spec

**Date:** 2026-07-10
**Status:** Draft
**Author:** Joel

## Overview

Desktop pomodoro timer app built with Tauri (Rust backend + HTML/CSS/JS vanilla frontend). Automatically changes Discord status to "Do Not Disturb" and sets Rich Presence with live countdown during pomodoro sessions. Includes customizable timers, multiple profiles, detailed statistics, system tray, and light/dark themes.

## Requirements

### Functional

1. **Pomodoro Timer**
   - Countdown timer with phases: Work → Short Break → Work → ... → Long Break → repeat
   - Configurable cycle count before long break (default: 4)
   - Start, Pause, Resume, Skip Phase, Stop controls
   - Timer runs in Rust (source of truth), survives UI reloads
   - Uses `Instant` for drift-free precision
   - Optional label/tag field on the timer view — user can type a label (e.g., "Estudio", "Trabajo", "Personal") before starting a work session. Label is saved with the session and used in stats pie chart. Break sessions inherit the label from the preceding work session.

2. **Predefined Profiles**
   - Clásico: 25 min work / 5 min short break / 15 min long break / 4 cycles
   - 52/17: 52 min work / 17 min short break / 17 min long break / 4 cycles
   - 90/20: 90 min work / 20 min short break / 20 min long break / 3 cycles
   - User can create unlimited custom profiles
   - Each profile: name, work_minutes, short_break_minutes, long_break_minutes, cycles_until_long_break
   - Active profile is persisted and restored on app launch

3. **Discord Integration**
   - **Rich Presence (official API):**
     - Shows "Trabajando" with live countdown during work phase
     - Shows "Descanso" with live countdown during break phase
     - Shows cycle count (e.g., "Pomodoro 2/4")
     - Clears Rich Presence when timer stops or app closes
     - Uses `discord-rich-presence` Rust crate
     - Requires Discord Application ID (user configures in settings)
   - **Do Not Disturb (unofficial):**
     - Before starting pomodoro: saves user's current Discord status
     - Changes status to `dnd` via Discord internal API using user token
     - On stop/pause/phase-change-to-break: restores original status
     - Token stored encrypted in SQLite settings
     - If token invalid/expired: notifies user, Rich Presence continues working

4. **Statistics**
   - SQLite database stores every completed session:
     - `sessions` table: id, start_time, end_time, duration_seconds, session_type (work/short_break/long_break), completed (bool), label (nullable), profile_name
   - Stats UI with Chart.js:
     - Bar chart: pomodoros completed per day (last 7/30 days)
     - Pie chart: time distribution by label/tag
     - Line chart: total focus time per week (last 12 weeks)
     - Streak counter: consecutive days with at least 1 completed pomodoro
   - Filter by date range
   - Export data as CSV

5. **System Tray**
   - Tray icon with context menu: Start/Pause, Skip Phase, Open Window, Quit
   - Icon changes color based on phase (red=work, green=break, gray=idle)
   - Closing window minimizes to tray (app keeps running)
   - Tray tooltip shows current phase + time remaining

6. **Notifications**
   - Native OS notification on phase change (via `notify-rust` crate)
   - Sound on phase change (configurable: on/off)
   - Notification text: "Trabajo terminado - Descanso de 5 min" or "Descanso terminado - A trabajar!"
   - Notifications can be disabled in settings

7. **Themes**
   - Light mode and dark mode with toggle button
   - Preference persisted in SQLite
   - CSS variables for all colors

8. **Settings**
   - Discord Application ID (for Rich Presence)
   - Discord user token (for DND)
   - Sound on/off
   - Notifications on/off
   - Theme preference
   - Minimize to tray on close (default: on)
   - All settings stored in SQLite `settings` table (key-value)

### Non-Functional

- **Performance:** Timer uses <1% CPU. App uses <50MB RAM.
- **Binary size:** <15MB (Tauri advantage)
- **Platform:** Linux (primary). Architecture allows future macOS/Windows support.
- **Reliability:** Timer survives window close, UI reload. State persists across app restarts if paused.

## Architecture

### Stack
- **Backend:** Rust + Tauri 2.x
- **Frontend:** HTML/CSS/JS vanilla (no framework)
- **Charts:** Chart.js (via CDN or bundled)
- **Database:** SQLite (via `rusqlite` crate)
- **Discord RPC:** `discord-rich-presence` crate
- **Notifications:** `notify-rust` crate
- **System tray:** Tauri built-in tray API

### Module Layout

```
MyPomodoro/
├── src-tauri/
│   ├── src/
│   │   ├── main.rs            # Tauri entry point, command registration
│   │   ├── timer/
│   │   │   ├── mod.rs         # Timer Engine - phases, cycles, ticking
│   │   │   └── state.rs       # Timer state struct
│   │   ├── discord/
│   │   │   ├── mod.rs         # Discord Manager coordinator
│   │   │   ├── rpc.rs          # Rich Presence sub-module
│   │   │   └── dnd.rs          # Do Not Disturb sub-module
│   │   ├── storage/
│   │   │   ├── mod.rs         # SQLite connection + migrations
│   │   │   ├── sessions.rs    # Session CRUD
│   │   │   ├── profiles.rs    # Profile CRUD
│   │   │   └── settings.rs     # Settings key-value CRUD
│   │   ├── tray.rs             # System tray setup + menu
│   │   ├── notifications.rs    # OS notifications + sound
│   │   └── commands.rs         # All Tauri command handlers
│   ├── Cargo.toml
│   └── tauri.conf.json
├── src/
│   ├── index.html             # Main app shell
│   ├── styles/
│   │   ├── main.css           # Global styles, CSS variables
│   │   ├── timer.css          # Timer view styles
│   │   ├── profiles.css       # Profiles view styles
│   │   └── stats.css          # Statistics view styles
│   ├── js/
│   │   ├── app.js             # App init, view routing
│   │   ├── timer.js           # Timer view logic + Tauri event listeners
│   │   ├── profiles.js        # Profile management UI
│   │   ├── stats.js           # Statistics charts + data fetching
│   │   └── settings.js        # Settings panel
│   └── assets/
│       ├── tray-icon-work.png
│       ├── tray-icon-break.png
│       ├── tray-icon-idle.png
│       └── sounds/
│           └── bell.wav
├── docs/
│   └── superpowers/
│       └── specs/
│           └── 2026-07-10-mypomodoro-design.md
└── README.md
```

### Tauri Commands (frontend → backend)

| Command | Parameters | Returns | Description |
|---------|-----------|---------|-------------|
| `start_timer` | `label: Option<String>` | `Result<()>` | Starts/resumes timer with optional label |
| `pause_timer` | none | `Result<()>` | Pauses timer |
| `skip_phase` | none | `Result<()>` | Skips current phase |
| `stop_timer` | none | `Result<()>` | Stops timer, resets to 0 |
| `get_timer_state` | none | `Result<TimerState>` | Returns current phase, time left, cycle count |
| `get_profiles` | none | `Result<Vec<Profile>>` | Lists all profiles |
| `save_profile` | `Profile` | `Result<i64>` | Creates/updates profile, returns ID |
| `delete_profile` | `id: i64` | `Result<()>` | Deletes profile |
| `set_active_profile` | `id: i64` | `Result<()>` | Sets active profile |
| `get_active_profile` | none | `Result<Profile>` | Returns active profile |
| `get_stats` | `from: String, to: String` | `Result<StatsData>` | Returns stats for date range |
| `get_sessions` | `from: String, to: String` | `Result<Vec<Session>>` | Returns sessions in range |
| `export_csv` | `from: String, to: String` | `Result<String>` | Returns CSV string |
| `get_settings` | none | `Result<HashMap<String,String>>` | Returns all settings |
| `update_setting` | `key: String, value: String` | `Result<()>` | Updates single setting |
| `test_discord_rpc` | none | `Result<()>` | Tests Rich Presence connection |
| `test_discord_dnd` | none | `Result<()>` | Tests DND status change |

### Tauri Events (backend → frontend)

| Event | Payload | Description |
|-------|---------|-------------|
| `timer_tick` | `{ seconds_left, total_seconds, phase, cycle, total_cycles }` | Emitted every second |
| `phase_change` | `{ new_phase, previous_phase, cycle, total_cycles }` | Emitted on phase transition |
| `cycle_complete` | `{ cycle, total_cycles }` | Emitted when a work phase completes |
| `session_saved` | `{ session_id, session_type, duration }` | Emitted when session saved to DB |
| `discord_status` | `{ rpc_active, dnd_active, error }` | Emitted on Discord state changes |
| `timer_finished` | `{ completed_cycles }` | Emitted when all cycles in profile complete |

### Data Flow

```
User clicks "Start"
  → Frontend: tauri.invoke('start_timer')
  → Rust Timer Engine: starts thread, ticks every 1s
    → Event 'timer_tick' → Frontend updates display
  → Rust Discord Manager:
    → RPC: sets Rich Presence with live countdown
    → DND: saves current Discord status, changes to 'dnd'

Timer reaches 0
  → Rust: phase_change (work → break)
  → Notification Manager: sound + OS notification
  → Discord Manager: updates Rich Presence ("Descanso - 5:00")
  → DND: restores original Discord status (user is on break)
  → SQLite: saves completed work session
  → Event 'phase_change' → Frontend changes UI color/phase

Break reaches 0
  → Rust: phase_change (break → work)
  → Notification Manager: sound + OS notification
  → Discord Manager: updates Rich Presence, sets DND again
  → Event 'phase_change' → Frontend changes UI

User clicks "Stop" or all cycles complete
  → Rust: stops timer
  → Discord Manager: clears Rich Presence, restores original status
  → Event 'timer_finished' or timer stopped
```

### Timer State Machine

```
States: Idle, Working, ShortBreak, LongBreak, Paused

Idle → Working (start)
Working → ShortBreak (timer hits 0, cycle < total_cycles)
Working → LongBreak (timer hits 0, cycle == total_cycles)
ShortBreak → Working (timer hits 0)
LongBreak → Idle (timer hits 0, all cycles done)
Working → Paused (pause)
Paused → Working (resume)
Any → Idle (stop)
Any → Next phase (skip)
```

### Discord DND Implementation

Discord's internal API (not officially documented) allows changing user status via:
- `PATCH https://discord.com/api/v9/users/@me/settings`
- Headers: `Authorization: <user_token>`
- Body: `{ "status": "dnd" }`

To save and restore:
1. Before DND: `GET https://discord.com/api/v9/users/@me/settings` → save `status` field
2. Set DND: `PATCH` with `{ "status": "dnd" }`
3. Restore: `PATCH` with saved status

**Security:** Token stored encrypted in SQLite using `aes-gcm` crate with a machine-specific key derived from hardware ID.

**Warning:** This uses Discord's internal API which is against Discord ToS. The user accepts this risk.

## Error Handling

| Scenario | Behavior |
|----------|----------|
| Discord not running | RPC + DND fail silently, log warning, app continues |
| Discord token invalid/expired | Notify user via OS notification + UI banner, RPC continues, DND disabled |
| SQLite database corrupt | Backup corrupt file, recreate database, log error |
| Timer drift | Prevented by using `Instant::now()` for elapsed time calculation |
| App closed during pomodoro | On reopen: if paused, restore paused state; if running, discard |
| Network error (Discord API) | Retry 3 times with exponential backoff, then fail silently |
| Profile deletion (active profile) | Fallback to first available profile, notify user |

## Testing Strategy

### Rust Unit Tests
- **Timer Engine:** Phase transitions, cycle counting, skip logic, pause/resume accuracy
- **Storage:** CRUD operations for sessions, profiles, settings
- **Discord Manager:** Mock HTTP responses for RPC and DND, test status save/restore

### Frontend Manual Tests
- Timer display updates correctly with tick events
- Profile creation/editing/deletion
- Stats charts render with mock data
- Theme toggle persists across restarts
- Settings panel saves/loads correctly

### Integration Tests (manual)
- Full flow: start → tick → phase change → notification → stats saved → Discord updated
- Discord not running: app still works
- Close window → tray → reopen → timer still running
- Switch profiles mid-session → timer resets to new profile settings

## Discord Application Setup

User must create a Discord application for Rich Presence:
1. Go to https://discord.com/developers/applications
2. Click "New Application", name it "MyPomodoro"
3. Copy the Application ID (Client ID)
4. (Optional) Upload app icon and assets for Rich Presence display
5. Paste Application ID in MyPomodoro settings

For DND, user must obtain their Discord user token:
1. Open Discord in browser
2. Open Developer Tools (F12) → Network tab
3. Send any message, find the request with `Authorization` header
4. Copy the token value
5. Paste in MyPomodoro settings (stored encrypted)

## Future Considerations (out of scope for v1)

- Steam integration (user deferred)
- Global keyboard shortcuts
- Cross-platform builds (macOS, Windows)
- Cloud sync for statistics
- Sound customization (upload your own bell)
- Auto-start with system