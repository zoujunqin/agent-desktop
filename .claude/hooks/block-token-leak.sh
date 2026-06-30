#!/usr/bin/env bash
# PreToolUse hook: edit/write any src/**/*.{ts,tsx}
# Enforces rule 02 — no token string literals in the React process.
#
# Reads hook JSON from stdin. Exits 2 to deny, 0 to allow.

set -euo pipefail

# Parse the JSON input via Python (more reliable than grep for nested JSON).
# Outputs each field on its own line; trailing newlines are stripped.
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
  # Python failed; fall back to allowing (avoid false positives on parse errors)
  exit 0
fi

FILE_PATH="$(echo "$PARSED" | sed '/^---NEW_STRING---$/,$d' | head -1)"
NEW_STRING="$(echo "$PARSED" | sed -n '/^---NEW_STRING---$/,$p' | tail -n +2)"

case "$FILE_PATH" in
  *src/*.ts|*src/*.tsx) ;;
  *) exit 0 ;;
esac

if [[ -z "$NEW_STRING" ]]; then
  exit 0
fi

# Patterns indicating tokens or localStorage credential writes.
# Note: 'access_token' / 'refresh_token' literal names are banned.
# We allow the literal only inside type definitions or comments under // allow: token-key-literal
PATTERNS=(
  '"access_token"'
  '"refresh_token"'
  'access_token:[[:space:]]*[A-Za-z0-9]'       # assignment with actual value
  'refresh_token:[[:space:]]*[A-Za-z0-9]'
  'localStorage\.setItem\([^,]+,\s*["'"'"'][A-Za-z0-9_\-]{8,}'  # suspicious localStorage value
  'sessionStorage\.setItem\([^,]+,\s*["'"'"'][A-Za-z0-9_\-]{8,}'
  'Authorization:[[:space:]]*Bearer'            # manual bearer header
  '["'"'"']Bearer[[:space:]]'                   # bearer in URL or string
)

# Allow-list: comments with explicit `allow: token-key-literal` token.
ALLOW_LINE='allow: token-key-literal'
NEW_STRING_TRIMMED="$(echo "$NEW_STRING" | grep -v "$ALLOW_LINE" || true)"

for pat in "${PATTERNS[@]}"; do
  if echo "$NEW_STRING_TRIMMED" | grep -qE "$pat"; then
    cat >&2 <<EOF
[block-token-leak] DENIED — found pattern matching '${pat}' in ${FILE_PATH}.

Per rule 02-tokens-rust-only:
  - access_token and refresh_token live ONLY in the Rust keyring (HttpClient cache).
  - The frontend must NEVER see, log, or persist them.
  - localStorage / sessionStorage must NEVER contain token-shaped values.

Fix:
  - Remove the token reference from the React side.
  - If you need the user identity, call the me() command (returns User only).
  - If you need to log, log on the Rust side and pass through crate::redact().
  - If this is genuinely a TypeScript type definition (key name) and not a value, append
    the comment "$ALLOW_LINE" to the line to opt out of this hook.

See .claude/skills/agent-desktop-secret-and-auth for the full rule.
EOF
    exit 2
  fi
done

exit 0