#!/bin/bash
# MyPomodoro - Install as system app
# Builds release binary and installs to ~/.local/bin + .desktop entry
# Usage: ./scripts/install.sh

set -e

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"
APP_NAME="mypomodoro"
INSTALL_DIR="$HOME/.local/bin"
DESKTOP_DIR="$HOME/.local/share/applications"
ICON_DIR="$HOME/.local/share/icons/hicolor/32x32/apps"

echo "[install] Building release binary..."
cargo build --release --manifest-path "$PROJECT_ROOT/src-tauri/Cargo.toml"

echo "[install] Installing binary to $INSTALL_DIR..."
mkdir -p "$INSTALL_DIR"
cp "$PROJECT_ROOT/src-tauri/target/release/mypomodoro" "$INSTALL_DIR/$APP_NAME"
chmod +x "$INSTALL_DIR/$APP_NAME"

echo "[install] Installing icon..."
mkdir -p "$ICON_DIR"
cp "$PROJECT_ROOT/src-tauri/icons/icon.png" "$ICON_DIR/$APP_NAME.png"

echo "[install] Creating .desktop entry..."
mkdir -p "$DESKTOP_DIR"
cat > "$DESKTOP_DIR/$APP_NAME.desktop" << EOF
[Desktop Entry]
Type=Application
Name=MyPomodoro
Comment=Pomodoro timer with Discord integration
Exec=env GDK_BACKEND=x11 WEBKIT_DISABLE_DMABUF_RENDERER=1 $INSTALL_DIR/$APP_NAME
Icon=$APP_NAME
Terminal=false
Categories=Utility;Productivity;
StartupNotify=true
EOF

echo "[install] Updating desktop database..."
update-desktop-database "$DESKTOP_DIR" 2>/dev/null || true

echo ""
echo "[install] Done! MyPomodoro installed."
echo "  Binary:  $INSTALL_DIR/$APP_NAME"
echo "  Desktop: $DESKTOP_DIR/$APP_NAME.desktop"
echo ""
echo "Search 'MyPomodoro' in your app menu or run: mypomomodoro"
