#!/bin/bash
# MyPomodoro - Update from git and reinstall
# Pulls latest code, rebuilds release, reinstalls
# Usage: ./scripts/update.sh

set -e

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"

echo "[update] Pulling latest code..."
git -C "$PROJECT_ROOT" pull

echo "[update] Rebuilding release..."
cargo build --release --manifest-path "$PROJECT_ROOT/src-tauri/Cargo.toml"

echo "[update] Reinstalling..."
bash "$SCRIPT_DIR/install.sh"

echo "[update] Done! MyPomodoro updated."
