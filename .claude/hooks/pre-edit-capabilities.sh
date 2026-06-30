#!/usr/bin/env bash
# PreToolUse hook: edit/write to src-tauri/capabilities/default.json
# Enforces the 4-file consistency rule (rule 03 + agent-desktop-tauri-plugin):
#   - For every plugin listed in this file, it must also be in Cargo.toml,
#     tauri.conf.json, AND lib.rs (with init).
#
# Reads hook JSON from stdin. Exits 2 to deny, 0 to allow.

set -euo pipefail

PARSED="$(python3 -c "
import sys, json
try:
    d = json.load(sys.stdin)
    ti = d.get('tool_input', {}) or {}
    print(ti.get('file_path', ''))
    print('---NEW_STRING---')
    print(ti.get('new_string', ''))
except Exception:
    pass
" 2>/dev/null || echo "")"
if [[ -z "$PARSED" ]]; then
  exit 0
fi

FILE_PATH="$(echo "$PARSED" | sed '/^---NEW_STRING---$/,$d' | head -1)"
NEW_STRING="$(echo "$PARSED" | sed -n '/^---NEW_STRING---$/,$p' | tail -n +2)"

case "$FILE_PATH" in
  *src-tauri/capabilities/default.json) ;;
  *) exit 0 ;;
esac

PROJECT_ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$PROJECT_ROOT"

if [[ -z "$NEW_STRING" ]]; then
  exit 0
fi

# Extract permission identifiers (e.g. "updater:default", "fs:default")
PLUGINS_NEEDED="$(echo "$NEW_STRING" | grep -oE '"[a-z-]+:[a-z-]+"' | sed 's/"//g' | sed 's/:.*//' | sort -u || true)"

[[ -z "$PLUGINS_NEEDED" ]] && exit 0

FAIL=0
for plugin in $PLUGINS_NEEDED; do
  case "$plugin" in
    core|core:*|webview|window|app|path|event|menu|tray|resources) continue ;;
  esac

  CARGO_HIT=0
  LIB_HIT=0

  grep -q "tauri-plugin-${plugin}\b" src-tauri/Cargo.toml && CARGO_HIT=1 || true

  # lib.rs plugin(...) call: tauri_plugin_X or tauri_plugin::X
  plugin_under="tauri_plugin_${plugin//-/_}"
  if grep -qE "${plugin_under}::" src-tauri/src/lib.rs; then
    LIB_HIT=1
  fi

  if [[ $CARGO_HIT -eq 0 ]]; then
    echo "[pre-edit-capabilities] FAIL — plugin '${plugin}' referenced in capabilities but missing from src-tauri/Cargo.toml" >&2
    FAIL=1
  fi
  if [[ $LIB_HIT -eq 0 ]]; then
    echo "[pre-edit-capabilities] FAIL — plugin '${plugin}' referenced in capabilities but no ${plugin_under}:: in src-tauri/src/lib.rs" >&2
    FAIL=1
  fi
done

if [[ $FAIL -ne 0 ]]; then
  cat >&2 <<'EOF'

You must update ALL FOUR of these to keep capability wiring consistent:
  1. src-tauri/Cargo.toml                 — add `tauri-plugin-X = "2"` (or omit)
  2. src-tauri/tauri.conf.json            — add `"plugins": { "X": { ... } }` block (if config)
  3. src-tauri/src/lib.rs                 — add `.plugin(tauri_plugin_X::init(...))` to builder
  4. src-tauri/capabilities/default.json  — add `"X:default"` permission

See `.claude/skills/agent-desktop-tauri-plugin` for the recipe.
EOF
  exit 2
fi

exit 0