#!/usr/bin/env bash
# PostToolUse hook: after editing files under src-tauri/src/**
# Auto-runs `cargo check` in the background. Failures surface but don't block (Claude may
# continue editing other files; the verify battery picks up the error).

set -euo pipefail

INPUT="$(cat)"

FILE_PATH="$(echo "$INPUT" | grep -o '"file_path"[^"]*"[^"]*"' | head -1 | sed 's/.*: *"//;s/"$//')"

case "$FILE_PATH" in
  */src-tauri/src/*) ;;
  *) exit 0 ;;
esac

PROJECT_ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$PROJECT_ROOT"

echo "[post-edit-cargo-check] running cargo check on ${FILE_PATH}..." >&2

if ! command -v cargo >/dev/null 2>&1; then
  echo "[post-edit-cargo-check] cargo not on PATH; skipping." >&2
  exit 0
fi

LOG=/tmp/cargo-check.log
nohup cargo check --manifest-path src-tauri/Cargo.toml >"$LOG" 2>&1 &
PID=$!

# Wait briefly so the user can see the result on this turn
sleep 2
if kill -0 "$PID" 2>/dev/null; then
  echo "[post-edit-cargo-check] still running (pid=$PID); tail $LOG later" >&2
  exit 0
fi

# Already finished — show outcome
if wait "$PID"; then
  echo "[post-edit-cargo-check] ✓ cargo check clean" >&2
  exit 0
else
  echo "[post-edit-cargo-check] ✗ cargo check failed; see $LOG" >&2
  tail -30 "$LOG" >&2 || true
  # Don't block — the next edit can also fail; let the verify battery be the source of truth
  exit 0
fi
