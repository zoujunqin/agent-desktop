#!/usr/bin/env bash
# PreToolUse hook: edit/write to src/lib/api-client.ts
# Enforces IPC contract (rule 03):
#   - exports must go through call<T>(...)
#   - snake_case Rust commands must wrap args in { req: ... } when function expects a struct
#   - camelCase on JS side
#
# Reads hook JSON from stdin (Claude's standard).
# Exits 2 to deny, 0 to allow.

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
  *src/lib/api-client.ts) ;;
  *) exit 0 ;;
esac

if [[ -z "$NEW_STRING" ]]; then
  exit 0
fi

# Check 1: every export const x = ... that uses call() must wrap payload args in { req: ... }
# Heuristic: if "call(\"<cmd>\", { <not req> : " → warn (exit 2)
HAS_CALL_WITH_ARGS=$(echo "$NEW_STRING" | grep -cE 'call\("?[a-z_]+"?,[[:space:]]*\{[[:space:]]*[a-z]+[[:space:]]*:' || true)
HAS_REQ=$(echo "$NEW_STRING" | grep -cE 'req[[:space:]]*:' || true)

if [[ "$HAS_CALL_WITH_ARGS" -gt 0 && "$HAS_REQ" -eq 0 ]]; then
    cat >&2 <<'EOF'
[pre-edit-ipc-shape] DENIED — args passed without { req: ... } wrapper.

Per rule 03-ipc-architecture, when the Rust command expects a #[derive(Deserialize)] request
struct, the frontend must pass `{ req: { ... } }`. Bare args deserialize to a unit struct silently.

Fix: change `call("foo", { payload: x })` to `call("foo", { req: { payload: x } })`
(or rename to wrap in `req` on the Rust side).

If the command truly does not take a request struct (uses inline primitives), split into
separate hook argument keys instead of a single object.
EOF
    exit 2
  fi
fi

# Check 2: function names must be camelCase (not snake_case) in `export const xxx =`
# Allow snake_case ONLY for the export alias if it's literally wrapping a Rust command
# that's also snake_case — but our convention is camelCase on JS, so flag.
if echo "$NEW_STRING" | grep -qE 'export[[:space:]]+const[[:space:]]+[a-z]+_[a-z_]+[[:space:]]*='; then
  cat >&2 <<'EOF'
[pre-edit-ipc-shape] DENIED — snake_case export found in api-client.ts.

Convention (rule 03): Rust commands are snake_case (e.g. `list_agents`),
but JS exports must be camelCase (e.g. `listAgents`). The Rust command name
is the string passed to call<T>().

Fix: rename `export const list_agents = ...` to `export const listAgents = ...`
EOF
  exit 2
fi

exit 0