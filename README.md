# MyPomodoro

Pomodoro timer desktop app built with Tauri (Rust + HTML/CSS/JS). Features:
- Pomodoro timer with work/break cycles
- Customizable profiles (25/5, 52/17, 90/20, or your own)
- Statistics with charts (pomodoros per day, time by label)
- CSV export
- Discord Rich Presence + Do Not Disturb integration
- System tray with quick controls
- Dark/light theme
- System notifications + sound

## Dependencies (Linux)

### System packages

```bash
# Ubuntu/Debian
sudo apt install build-essential pkg-config libssl-dev libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev

# Fedora
sudo dnf install gcc pkgconf-pkg-config openssl-devel webkit2gtk4.1-devel libappindicator-gtk3-devel librsvg2-devel

# Arch
sudo pacman -S base-devel pkgconf openssl webkit2gtk libayatana-appindicator librsvg
```

### Rust toolchain

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup default stable
```

### Tauri CLI (optional, for `cargo tauri` commands)

```bash
cargo install tauri-cli --version "^2"
```

## Quick start

```bash
# Run in dev mode (builds if needed, launches with correct env vars)
./scripts/run.sh

# Or build and install as a system app
./scripts/install.sh

# Update from git + reinstall
./scripts/update.sh
```

After `install.sh`, search "MyPomodoro" in your app menu or run `mypomodoro` from terminal.

## Environment variables (Wayland compatibility)

The app needs these env vars on Wayland systems to avoid rendering issues:

```bash
export GDK_BACKEND=x11
export WEBKIT_DISABLE_DMABUF_RENDERER=1
```

The `run.sh` and `install.sh` scripts set these automatically. The `.desktop` entry also includes them.

## Build manually

```bash
# Debug build
cargo build --manifest-path src-tauri/Cargo.toml

# Release build
cargo build --release --manifest-path src-tauri/Cargo.toml

# Run tests
cargo test --manifest-path src-tauri/Cargo.toml
```

## Project structure

```
MyPomodoro/
├── scripts/
│   ├── run.sh          # Dev launcher (sets env vars, runs debug binary)
│   ├── install.sh      # Release build + install to ~/.local/bin + .desktop
│   └── update.sh       # git pull + rebuild + reinstall
├── src/                # Frontend (HTML/CSS/JS)
│   ├── index.html
│   ├── js/
│   │   ├── app.js          # Tab navigation, theme toggle
│   │   ├── timer.js        # Timer display, controls, event listeners
│   │   ├── profiles.js     # Profile CRUD UI
│   │   ├── stats.js        # Stats + charts (Chart.js)
│   │   ├── settings.js     # Settings UI
│   │   ├── tauri-helpers.js # Safe Tauri API wrapper
│   │   └── chart.umd.min.js # Chart.js library (vendored)
│   └── styles/
│       ├── main.css       # Base styles, theme vars, buttons, inputs
│       ├── timer.css      # Timer circle, progress ring, cycle dots
│       ├── profiles.css   # Profile cards, editor
│       └── stats.css       # Stats cards, chart containers
├── src-tauri/          # Backend (Rust)
│   ├── Cargo.toml
│   ├── tauri.conf.json
│   ├── capabilities/
│   │   └── default.json    # Tauri permissions
│   ├── icons/
│   │   └── icon.png        # App icon (32x32 RGBA)
│   └── src/
│       ├── main.rs         # Entry point
│       ├── lib.rs          # App setup, state management, command registration
│       ├── commands.rs     # Tauri commands (start/pause/skip/stop timer, profiles, stats, settings, Discord)
│       ├── tray.rs         # System tray icon + menu
│       ├── notifications.rs # System notifications + sound
│       ├── timer/
│       │   ├── mod.rs      # Timer thread, phase completion logic, Discord/tray updates
│       │   └── state.rs    # TimerState struct, Phase enum, phase transitions
│       ├── storage/
│       │   ├── mod.rs      # DB init, schema, seed data
│       │   ├── profiles.rs # Profile CRUD
│       │   ├── sessions.rs # Session records, CSV export
│       │   └── settings.rs # Settings key-value store
│       └── discord/
│           ├── mod.rs
│           ├── rpc.rs      # Discord Rich Presence (IPC)
│           └── dnd.rs      # Discord Do Not Disturb (HTTP API)
└── docs/
```

## Data storage

- SQLite database at `~/.local/share/com.mypomodoro.app/mypomodoro.db`
- Tables: `sessions`, `profiles`, `settings`
- Predefined profiles: Clásico (25/5/15), 52/17, 90/20

## Discord integration (optional)

1. **Rich Presence**: Create a Discord app at https://discord.com/developers/applications, copy the Application ID into Settings.
2. **Do Not Disturb**: Requires your Discord user token. Sets DND during work phases, restores on break.

Both are optional — the timer works without Discord.

## Troubleshooting

| Problem | Fix |
|---------|-----|
| Window doesn't appear | `export GDK_BACKEND=x11` |
| Blank screen / GBM errors | `export WEBKIT_DISABLE_DMABUF_RENDERER=1` |
| "State not managed" error | Rebuild after code changes: `cargo build` |
| Tray icon missing | Non-fatal, app works without tray |
| Discord connection refused | Discord not running, or no App ID configured — non-fatal |
| Sound not playing | Install `alsa-utils` (aplay) or `pulseaudio-utils` (paplay) |

## TODO / Known limitations

- [ ] Tauri auto-updater not configured (requires release signing + manifest server)
- [ ] Discord RPC blocks main thread for 3s during test commands
- [ ] No macOS/Windows build tested
- [ ] Sound only implemented for Linux
- [ ] No keyboard shortcuts
- [ ] No auto-start next phase toggle setting
