#!/bin/bash
# MyPomodoro - Dev launcher
# Usage: ./scripts/run.sh

set -e

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"
BIN="$PROJECT_ROOT/src-tauri/target/debug/mypomodoro"

# Build if binary doesn't exist
if [ ! -f "$BIN" ]; then
    echo "[run] Building debug binary..."
    cargo build --manifest-path "$PROJECT_ROOT/src-tauri/Cargo.toml"
fi

# Launch with env vars for Wayland/X11 compatibility
export GDK_BACKEND=x11
export WEBKIT_DISABLE_DMABUF_RENDERER=1

echo "[run] Launching MyPomodoro..."
# setsid detaches from terminal so app survives terminal close
setsid "$BIN" >/dev/null 2>&1 &
echo "[run] MyPomodoro launched (PID: $!)"
