#!/usr/bin/env bash
# PreToolUse hook: edit/write any src/**/*.{ts,tsx}
# Enforces rule 03 — no direct fetch / EventSource / XMLHttpRequest in src/.
# Only `src/lib/tauri-bridge.ts` (the wrapper) is allowed to import from "@tauri-apps/api/core".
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

# Only apply to src/**/*.{ts,tsx}
case "$FILE_PATH" in
  *src/*) ;;
  *) exit 0 ;;
esac
case "$FILE_PATH" in
  *.ts|*.tsx) ;;
  *) exit 0 ;;
esac
# Allow the single bridge file
case "$FILE_PATH" in
  *src/lib/tauri-bridge.ts) exit 0 ;;
esac

if [[ -z "$NEW_STRING" ]]; then
  exit 0
fi

# Patterns that scream "direct backend call" from the frontend.
PATTERNS=(
  'fetch\([[:space:]]*["'"'"']https?:'      # fetch("https://...") or fetch('http://...')
  'fetch\([[:space:]]*["'"'"']/'            # fetch("/...") — relative URLs hit the WebView's host
  'new[[:space:]]+EventSource\('            # EventSource — bypasses our SSE relay
  'new[[:space:]]+XMLHttpRequest\('         # XHR
  'axios\.'                                  # any axios call
  'got\.'                                    # any got call
  'http\.get\(|http\.post\('                 # node-fetch-style
  'from[[:space:]]+"@tauri-apps/api/core"'   # direct invoke import — must go via call<T>()
)

for pat in "${PATTERNS[@]}"; do
  if echo "$NEW_STRING" | grep -qE "$pat"; then
    cat >&2 <<EOF
[block-direct-fetch] DENIED — found pattern '${pat}' in ${FILE_PATH}.

Per rule 03-ipc-architecture, all backend calls must go through:
    src/lib/api-client.ts → tauri-bridge.call<T>() → commands/*.rs → HttpClient → Java

The frontend must NOT:
  - call fetch(X) / XMLHttpRequest / EventSource
  - import invoke directly from "@tauri-apps/api/core"
  - use axios / got / etc.

Fix:
  1. Add (or extend) a wrapper in src/lib/api-client.ts:
       export const myCall = (args): Promise<Response> => call<Response>("my_command", { req: args });
  2. Use that wrapper from your component / hook.

See .claude/skills/agent-desktop-add-ipc-command for the full 5-layer recipe.
EOF
    exit 2
  fi
done

exit 0