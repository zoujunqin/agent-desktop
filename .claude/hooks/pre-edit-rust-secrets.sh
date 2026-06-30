#!/usr/bin/env bash
# PreToolUse hook: edit/write to src-tauri/src/services/secrets.rs
# Enforces testing requirement on keyring changes (rule 02 + agent-desktop-secret-and-auth).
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

case "$FILE_PATH" in
  *src-tauri/src/services/secrets.rs) ;;
  *) exit 0 ;;
esac

PROJECT_ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
ACTUAL_FILE="${PROJECT_ROOT}/src-tauri/src/services/secrets.rs"

if [[ ! -f "$ACTUAL_FILE" ]]; then
  exit 0  # file doesn't exist yet — let it be created
fi

# Check that there is a `#[cfg(test)] mod tests` block (the existing convention)
if ! grep -qE '#\[cfg\(test\)\]\s*mod\s+tests' "$ACTUAL_FILE"; then
  cat >&2 <<'EOF'
[pre-edit-rust-secrets] DENIED — secrets.rs has no #[cfg(test)] mod tests block.

Per rule 02-tokens-rust-only + agent-desktop-secret-and-auth, any change to secrets.rs
MUST keep or add a test module. The keyring integration test is gated on
AGENT_DESKTOP_KEYRING_TEST=1 (so unit tests stay runnable in CI without touching the
real OS keychain).

Required minimum:
  #[cfg(test)]
  mod tests {
      use super::*;

      #[test]
      fn save_load_clear_roundtrip() {
          // gated by env::var("AGENT_DESKTOP_KEYRING_TEST").is_ok()
      }
  }

Add this block at the bottom of secrets.rs before saving.
EOF
  exit 2
fi

exit 0